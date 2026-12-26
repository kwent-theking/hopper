//! Porting a mod straight from Modrinth: check it, convert what its source allows, and generate
//! the project. Shared by the command line and the website.

use crate::builds::Build;
use crate::convert::{self, JavaFile};
use crate::generate::{self, Project, Source};
use crate::library::Library;
use crate::limits::{Limits, MAX_FILE};
use crate::meta::Stated;
use crate::modrinth::{self, Checked};
use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek};

/// The source zip is at most this big. Most of a big one is textures and sounds, which aren't kept.
const MAX_SOURCE: u64 = 200 << 20;

pub struct Ported {
    pub checked: Checked,
    pub project: Project,
    /// Why the source wasn't converted, when it wasn't.
    pub source_note: Option<String>,
    /// The license is only what the person said: a local jar Modrinth doesn't know.
    pub unverified: bool,
    /// See [`Local::same_id`].
    pub same_id: Option<modrinth::Project>,
}

/// Ports `target` to the build that `build` gives for the Minecraft versions of the mod's file;
/// `private` makes a private port when the license allows one (see [`crate::check_for`]).
pub fn port(
    library: &Library,
    target: &str,
    game: Option<&str>,
    build: impl FnOnce(&[String]) -> &'static Build,
    max_jar: u64,
    private: bool,
) -> Result<Ported, String> {
    let f = modrinth::fetch(library, target, game, max_jar, private)?;
    let Some(jar) = &f.jar else {
        return Err(f.checked.report.summary.clone());
    };
    let project = modrinth::Project {
        slug: f.checked.slug.clone(),
        title: f.checked.title.clone(),
        icon_url: f.checked.icon_url.clone(),
        license: f.license.clone(),
        source_url: f.source_url.clone(),
    };
    let (project, source_note) =
        generate_for(library, &project, (jar, f.sha512.as_deref()), build(&f.checked.games), f.checked.report.private)?;
    Ok(Ported { checked: f.checked, project, source_note, unverified: false, same_id: None })
}

/// A jar from this computer, checked.
pub struct Local {
    pub checked: Checked,
    /// The license is only what the person said: Modrinth doesn't have the file.
    pub unverified: bool,
    /// A mod on Modrinth with the id of a jar it doesn't have: the jar may be a changed copy of it.
    pub same_id: Option<modrinth::Project>,
    project: modrinth::Project,
    /// What Hopper reads of the jar; empty when the license stopped the check.
    jar: Vec<u8>,
    /// The hash of the whole jar, for a file Modrinth has.
    sha512: Option<String>,
}

/// Checks a jar from this computer; `name` is its file name. A file Modrinth has is checked as from
/// its link: the license there counts, not `license`, which is what the person says it is and only
/// used for a file Modrinth doesn't know.
pub fn check_jar(library: &Library, jar: &[u8], name: &str, license: Option<&str>, private: bool) -> Result<Local, String> {
    let (project, games) = match modrinth::project_of(jar)? {
        Some(known) => known,
        None => (
            modrinth::Project {
                slug: String::new(),
                title: crate::meta::one_line(name),
                icon_url: None,
                license: license.ok_or("Modrinth doesn't know this file: give its license with --license <SPDX id>")?.to_string(),
                source_url: None,
            },
            Vec::new(),
        ),
    };
    let mut local = check_file(library, project, jar, name, games, private)?;
    if let Some(scan) = local.checked.report.scan.as_ref().filter(|_| local.unverified) {
        local.same_id = modrinth::project_named(&scan.mod_id)?;
    }
    Ok(local)
}

/// [`check_jar`], once Modrinth answered about the file: `games` are the Minecraft versions it lists
/// for it. The license comes first here too: a jar
/// whose license stops porting isn't read.
fn check_file(
    library: &Library,
    p: modrinth::Project,
    jar: &[u8],
    name: &str,
    games: Vec<String>,
    private: bool,
) -> Result<Local, String> {
    let unverified = p.slug.is_empty();
    let sha512 = (!unverified).then(|| modrinth::sha512(jar));
    if let Some(checked) = modrinth::stopped(&p, private) {
        return Ok(Local { checked, unverified, same_id: None, project: p, jar: Vec::new(), sha512 });
    }
    let jar = modrinth::slim(std::io::Cursor::new(jar))?;
    let mut report = crate::check_for(library, &p.license, Some(&jar), private).map_err(|e| e.0)?;
    let scan = report.scan.as_ref().ok_or(report.summary.as_str())?;
    let title = if unverified && !scan.name.is_empty() { scan.name.clone() } else { p.title };
    let mut conflict = None;
    if unverified {
        let stated = |s: &Stated| Some((s.clone(), crate::license::conflict(&s.license, &p.license)?));
        conflict = scan.stated_licenses.iter().find_map(stated);
        if conflict.is_none() {
            conflict = closed_license_file(&jar, scan)?.map(|file| {
                let license = "All rights reserved".to_string();
                (
                    Stated { file, license },
                    "\"all rights reserved\", so Hopper doesn't port it, whatever --license says".to_string(),
                )
            });
        }
    }
    if let Some((stated, why)) = conflict {
        report.summary =
            format!("In the jar, {} says {why}. If it is your mod, set its license there and build it again.", stated.file);
        // The jar's license, not the typed one: that isn't what stopped it.
        report.license.id = stated.license;
        report.license.verdict = crate::license::Verdict::Stop;
        report.license.private = false;
        report.license.reason = report.summary.clone();
        report.verdict = crate::Overall::CantPort;
        (report.scan, report.sunrise, report.private) = (None, None, false);
    }
    let project = modrinth::Project { title, ..p };
    let checked = Checked {
        slug: project.slug.clone(),
        title: project.title.clone(),
        icon_url: project.icon_url.clone(),
        version: None,
        file: Some(name.to_string()),
        games,
        report,
    };
    Ok(Local { checked, unverified, same_id: None, project, jar, sha512 })
}

/// The license file in `jar` that says all rights are reserved, if one does (see
/// [`crate::license::closed_text`]). The files of the bundled mods read as the mod count too. Only for a
/// file Modrinth doesn't have: for the others, the license there counts.
fn closed_license_file(jar: &[u8], scan: &crate::Scan) -> Result<Option<String>, String> {
    let limits = Limits::default();
    let mut zip = limits.open(Cursor::new(jar))?;
    if let Some(file) = closed_in(&mut zip, &limits)? {
        return Ok(Some(file));
    }
    for (name, &at) in scan.bundled_read.iter().zip(&scan.bundled_at) {
        let entry = zip.by_index(at).map_err(|e| format!("{name}: {e}"))?;
        let bytes = limits.unpack(entry, u64::MAX).map_err(|e| format!("{name}: {e}"))?;
        if let Some(file) = closed_in(&mut limits.open(Cursor::new(&bytes))?, &limits)? {
            return Ok(Some(format!("{name}'s {file}")));
        }
    }
    Ok(None)
}

fn closed_in<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, limits: &Limits) -> Result<Option<String>, String> {
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| limits.check().err().unwrap_or(e.to_string()))?;
        if !crate::mod_page::license_file(entry.name()) {
            continue;
        }
        let name = crate::meta::one_line(entry.name());
        let bytes = limits.unpack(entry, MAX_FILE).map_err(|e| format!("{name}: {e}"))?;
        if crate::license::closed_text(&text(&bytes)) {
            return Ok(Some(name));
        }
    }
    Ok(None)
}

/// A text file's text. Windows can save one as UTF-16, which starts with a mark that says so.
fn text(bytes: &[u8]) -> std::borrow::Cow<'_, str> {
    let units = |unit: fn([u8; 2]) -> u16| bytes.as_chunks().0.iter().map(|&b| unit(b)).collect::<Vec<_>>();
    match bytes {
        [0xFF, 0xFE, ..] => String::from_utf16_lossy(&units(u16::from_le_bytes)).into(),
        [0xFE, 0xFF, ..] => String::from_utf16_lossy(&units(u16::from_be_bytes)).into(),
        _ => String::from_utf8_lossy(bytes),
    }
}

/// Ports a jar from this computer that [`check_jar`] checked: what stops the check stops the port.
/// `build` gives the build, as for [`port`].
pub fn port_jar(library: &Library, local: Local, build: impl FnOnce(&[String]) -> &'static Build) -> Result<Ported, String> {
    let Local { checked, unverified, same_id, project, jar, sha512 } = local;
    if checked.report.verdict == crate::Overall::CantPort {
        return Err(checked.report.summary);
    }
    let (project, source_note) =
        generate_for(library, &project, (&jar, sha512.as_deref()), build(&checked.games), checked.report.private)?;
    Ok(Ported { checked, project, source_note, unverified, same_id })
}

/// Whether a source file's class is in the mod's jar: a repository can have other mods too, and classes that
/// came after the jar.
fn in_jar(classes: &BTreeSet<String>, path: &str) -> bool {
    let Some(path) = path.strip_suffix(".java") else { return false };
    let folders = path.match_indices('/').map(|(at, _)| &path[at + 1..]);
    std::iter::once(path).chain(folders).any(|class| classes.contains(class))
}

/// The Java files of the mod's classes, and the address they were read from: the branch or tag for the
/// jar's version, or else the default branch.
fn read_source(src: &str, jar: &[u8], build: &Build) -> Result<(Vec<JavaFile>, String), String> {
    let loader = crate::meta::loader_of(jar).unwrap_or_default();
    let classes = crate::mod_page::classes(jar)?;
    if classes.is_empty() {
        return Err("the mod has no code of its own".into());
    }
    let read = |at: Option<&modrinth::Ref>| -> Result<Vec<JavaFile>, String> {
        let files = modrinth::java_sources(src, at, loader, MAX_SOURCE)?.into_iter();
        let files = files.filter(|(path, _)| in_jar(&classes, path)).map(|(path, text)| JavaFile { path, text }).collect();
        Ok(convert::one_of_each(files, &build.game, loader))
    };
    let refs = modrinth::refs(src).unwrap_or_default();
    let version = generate::metadata(jar)?.version;
    let at = crate::branches::fitting(&refs, &version, &build.game, loader);
    let fitting = at.zip(modrinth::github_repo(src)).and_then(|(at, (owner, repo))| {
        let files = read(Some(at)).ok().filter(|files| !files.is_empty())?;
        Some((files, format!("https://github.com/{owner}/{repo}/tree/{}", at.name)))
    });
    // Its name can mislead: when it lacks more than a few of the jar's classes, the default branch may have more.
    let files = match fitting {
        Some((files, from)) if files.len() * 20 >= classes.len() * 19 => return Ok((files, from)),
        Some((files, from)) => match read(None) {
            Ok(others) if others.len() > files.len() => others,
            _ => return Ok((files, from)),
        },
        None => read(None)?,
    };
    if files.is_empty() {
        return Err(format!("the source at {src} has none of the mod's classes as Java"));
    }
    Ok((files, src.to_string()))
}

/// The project for a downloaded jar: converts what the mod's public source allows (only called
/// once the license allowed the jar to be downloaded), then generates. Also gives why nothing
/// was converted, when nothing was. A private port reads no source. `jar` comes with the hash that Modrinth has
/// of the whole file, when it has the file.
pub fn generate_for(
    library: &Library,
    p: &modrinth::Project,
    (jar, sha512): (&[u8], Option<&str>),
    build: &Build,
    private: bool,
) -> Result<(Project, Option<String>), String> {
    let url = if p.slug.is_empty() { String::new() } else { format!("https://modrinth.com/mod/{}", p.slug) };
    let (converted, source_note) = match p.source_url.as_deref() {
        _ if private => (None, Some("A private port: Hopper didn't read the mod's source code.".to_string())),
        None if p.slug.is_empty() => (None, Some("Hopper had only the mod's jar, so nothing was converted.".to_string())),
        None => (None, Some("The mod links no source code on Modrinth, so nothing was converted.".to_string())),
        Some(src) => match read_source(src, jar, build) {
            Ok((files, from)) => (Some((convert::convert(library, &files, &generate::key_id), from)), None),
            Err(why) => (None, Some(format!("Nothing was converted: {why}."))),
        },
    };
    let source = Source {
        title: &p.title,
        url: &url,
        license: &p.license,
        converted: converted.as_ref().map(|(c, src)| (c, src.as_str())),
        unconverted: source_note.as_deref(),
        source_code: p.source_url.as_deref(),
        build,
        sha512,
        private,
    };
    let project = generate::generate(library, &source, jar)?;
    Ok((project, source_note))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builds::{self, Target};
    use std::io::Write;

    /// A made-up jar: its metadata file, a language file, a license text, and `extra` files.
    fn jar(metadata: (&str, &str), extra: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let files = [metadata, ("assets/demo/lang/en_us.json", r#"{"key.demo.go":"Go"}"#), ("LICENSE", "Made-up license text")];
        for (name, text) in files.into_iter().chain(extra.iter().copied()) {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    /// A Fabric jar that states `license`, or none.
    fn fabric(license: Option<&str>) -> Vec<u8> {
        let license = license.map(|l| format!(r#","license":"{l}""#)).unwrap_or_default();
        jar(("fabric.mod.json", &format!(r#"{{"id":"demo","name":"Demo","authors":["Ana"]{license}}}"#)), &[])
    }

    #[test]
    fn only_the_source_of_classes_in_the_jar_is_read() {
        let inner =
            jar(("fabric.mod.json", r#"{"id":"demo-core"}"#), &[("demo/core/Core.class", ""), ("demo/core/Core$1.class", "")]);
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in [("demo/Main.class", &b""[..]), ("META-INF/jars/core.jar", &inner), ("META-INF/jars/other.jar", b"")]
        {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        let classes = crate::mod_page::classes(&z.finish().unwrap().into_inner()).unwrap();
        assert_eq!(classes.iter().collect::<Vec<_>>(), ["demo/Main", "demo/core/Core"]);
        for path in ["demo/Main.java", "src/main/java/demo/Main.java", "core/src/client/java/demo/core/Core.java"] {
            assert!(in_jar(&classes, path), "{path}");
        }
        for path in
            ["src/main/java/other/Main.java", "Main.java", "src/main/java/demo/Main.kt", "src/main/java/a.demo/Main2.java"]
        {
            assert!(!in_jar(&classes, path), "{path}");
        }
    }

    /// A jar Modrinth doesn't know, with the license someone typed.
    fn typed(license: &str) -> modrinth::Project {
        let (slug, title) = (String::new(), "demo-1.0.jar".to_string());
        modrinth::Project { slug, title, icon_url: None, license: license.into(), source_url: None }
    }

    /// The same mod when Modrinth has the file.
    fn known(license: &str) -> modrinth::Project {
        modrinth::Project { slug: "demo".into(), title: "Demo".into(), ..typed(license) }
    }

    fn made(p: modrinth::Project, jar: &[u8], private: bool) -> Result<Ported, String> {
        made_for(p, jar, builds::newest(Target::Horizon), private)
    }

    /// Checked, then ported: whatever is ported, the check calls portable.
    fn made_for(p: modrinth::Project, jar: &[u8], build: &'static Build, private: bool) -> Result<Ported, String> {
        let library = Library::default();
        port_jar(&library, check_file(&library, p, jar, "demo-1.0.jar", Vec::new(), private)?, |_| build)
    }

    fn file(p: &Ported, name: &str) -> Option<String> {
        p.project.files.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8_lossy(b).into_owned())
    }

    #[test]
    fn a_file_modrinth_has_is_ported_as_from_its_link() {
        let jar = fabric(None);
        let ported = made(known("MIT"), &jar, false).unwrap();
        let slim = modrinth::slim(Cursor::new(&jar)).unwrap();
        let link = generate_for(
            &Library::default(),
            &known("MIT"),
            (&slim, Some(&modrinth::sha512(&jar))),
            builds::newest(Target::Horizon),
            false,
        )
        .unwrap();
        assert_eq!(ported.project.files, link.0.files);
        assert!(!ported.unverified && file(&ported, "README.md").unwrap().contains("https://modrinth.com/mod/demo"));
        // Its license there decides, private port or not.
        for private in [false, true] {
            assert!(made(known("LicenseRef-All-Rights-Reserved"), &jar, private).is_err());
        }
    }

    #[test]
    fn a_port_names_the_originals_jar_for_its_files() {
        let texture = ("assets/demo/textures/a.png", "not really");
        let of = |p, extra: &[_], private| {
            let jar = jar(("fabric.mod.json", r#"{"id":"demo","version":"1.0"}"#), extra);
            let ported = made(p, &jar, private).unwrap();
            (file(&ported, "horizon-mod.toml").unwrap(), file(&ported, "README.md").unwrap(), modrinth::sha512(&jar))
        };
        // No code: the whole jar.
        let (manifest, readme, hash) = of(known("MIT"), &[texture], false);
        assert!(manifest.ends_with(&format!("[[jar]]\nid = \"demo\"\nversion = \"1.0\"\nsha512 = \"{hash}\"\n")), "{manifest}");
        assert!(readme.contains("cargo horizon-mod use-jar path/to/the-original.jar\n"), "{readme}");
        // With code, only what doesn't need it.
        let (manifest, readme, _) = of(known("MIT"), &[texture, ("demo/Main.class", "")], false);
        assert!(manifest.ends_with("take = [\"assets/demo\"]\n") && readme.contains("--take assets/demo\n"), "{manifest}");
        // The launcher couldn't find a jar that isn't on Modrinth, and a private port takes nothing.
        assert!(!of(typed("MIT"), &[texture], false).0.contains("[[jar]]"));
        assert!(!of(typed("LicenseRef-Custom"), &[texture], true).0.contains("[[jar]]"));
        assert!(!of(known("MIT"), &[], false).0.contains("[[jar]]"));
    }

    #[test]
    fn a_file_modrinth_has_gets_a_build_for_its_minecraft_version() {
        let library = Library::default();
        let port = |p, games: &[&str]| {
            let games = games.iter().map(|g| g.to_string()).collect();
            let local = check_file(&library, p, &fabric(None), "demo-1.0.jar", games, false).unwrap();
            let ported = port_jar(&library, local, |games| builds::newest_for(Target::Horizon, games)).unwrap();
            (file(&ported, "horizon-mod.toml").unwrap(), ported.checked.games)
        };
        let (manifest, games) = port(known("MIT"), &["26.3"]);
        assert!(manifest.contains("game = \"26.3\""), "{manifest}");
        assert_eq!(games, ["26.3"]);
        // Modrinth doesn't know the file: the newest build.
        let (manifest, games) = port(typed("MIT"), &[]);
        assert!(manifest.contains(&builds::newest(Target::Horizon).commit) && games.is_empty(), "{manifest}");
    }

    #[test]
    fn a_typed_license_goes_through_the_same_check() {
        for license in ["ARR", "All Rights Reserved", "", "none", "CC-BY-NC-4.0", "cc-by-nd-4.0"] {
            for private in [false, true] {
                // The license comes first: these bytes aren't even a jar.
                let refused = made(typed(license), b"not a jar", private).err().unwrap();
                assert!(!refused.contains("jar"), "{license}: {refused}");
            }
        }
        assert!(made(typed("LicenseRef-Custom"), &fabric(None), false).is_err());
        let ported = made(typed("MIT"), &fabric(None), false).unwrap();
        assert!(ported.unverified && file(&ported, "horizon-mod.toml").unwrap().contains("Port of Demo by Ana (MIT), started"));
        assert!(file(&ported, "assets/demo/lang/en_us.json").is_some() && file(&ported, "LICENSE").is_some());
    }

    #[test]
    fn a_private_port_of_a_local_jar_copies_nothing() {
        let ported = made(typed("LicenseRef-Custom"), &fabric(None), true).unwrap();
        assert!(file(&ported, "assets/demo/lang/en_us.json").is_none() && file(&ported, "LICENSE").is_none());
        assert!(file(&ported, "README.md").unwrap().contains("Private port: for your own use only"));
        assert!(file(&ported, "AGENTS.md").unwrap().contains("This is a private port"));
    }

    #[test]
    fn a_jar_that_says_it_is_closed_is_refused_whatever_was_typed() {
        let neoforge = "license=\"All Rights Reserved\"\n[[mods]]\nmodId=\"demo\"\ndisplayName=\"Demo\"\n";
        let closed = [
            fabric(Some("All Rights Reserved")),
            fabric(Some("ARR")),
            fabric(Some("CC BY-NC-SA 4.0")),
            jar(("META-INF/neoforge.mods.toml", neoforge), &[]),
        ];
        for jar in &closed {
            for (license, private) in [("MIT", false), ("LicenseRef-Custom", true)] {
                assert!(made(typed(license), jar, private).err().unwrap().contains("whatever --license says"));
            }
        }
        // An open license in the jar allows nothing by itself.
        assert!(made(typed("ARR"), &fabric(Some("CC0-1.0")), true).is_err());
    }

    #[test]
    fn a_jar_that_states_another_license_is_refused_by_the_check_and_the_port() {
        let library = Library::default();
        for stated in
            ["Proprietary", "PolyForm-Shield-1.0.0", "Custom - do not redistribute", "GPL-3.0-only", "All rights reserved"]
        {
            let jar = fabric(Some(stated));
            let report = check_file(&library, typed("MIT"), &jar, "demo-1.0.jar", Vec::new(), false).unwrap().checked.report;
            assert!(report.verdict == crate::Overall::CantPort && report.license.verdict == crate::license::Verdict::Stop);
            assert!(report.scan.is_none() && report.summary.contains(stated), "{}", report.summary);
            assert!(report.license.id == stated && !report.license.private);
            assert_eq!(made(typed("MIT"), &jar, false).err(), Some(report.summary));
        }
        assert!(made(typed("GPL-3.0-only"), &fabric(Some("GPL-3.0-only")), false).is_ok());
        // For a file Modrinth has, the license there counts.
        assert!(made(known("MIT"), &fabric(Some("GPL-3.0-only")), false).is_ok());
    }

    /// A Fabric jar without code around the bundled mod `inner`.
    fn around(license: Option<&str>, inner: &[u8]) -> Vec<u8> {
        let license = license.map(|l| format!(r#","license":"{l}""#)).unwrap_or_default();
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in
            [("fabric.mod.json", format!(r#"{{"id":"outer"{license}}}"#).as_bytes()), ("META-INF/jars/demo-core.jar", inner)]
        {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn a_bundled_mod_that_is_read_counts_with_its_license() {
        for outer in [None, Some("MIT")] {
            let refused = made(typed("MIT"), &around(outer, &fabric(Some("ARR"))), false).err().unwrap();
            assert!(refused.contains("demo-core.jar's fabric.mod.json says its license is \"ARR\""), "{refused}");
            assert!(made(typed("MIT"), &around(outer, &fabric(Some("GPL-3.0-only"))), false).is_err());
            for inner in [None, Some("MIT")] {
                assert!(made(typed("MIT"), &around(outer, &fabric(inner)), false).is_ok());
            }
        }
        // The outer jar's own still counts, and so does a file for another loader in the bundled mod.
        assert!(made(typed("MIT"), &around(Some("ARR"), &fabric(Some("MIT"))), false).is_err());
        let both = jar(("fabric.mod.json", r#"{"id":"demo"}"#), &[("META-INF/neoforge.mods.toml", "license=\"ARR\"")]);
        assert!(made(typed("MIT"), &around(None, &both), false).is_err());
    }

    #[test]
    fn the_licenses_of_all_metadata_files_count() {
        let toml = "license=\"All Rights Reserved\"\n[[mods]]\nmodId=\"demo\"\n";
        for file in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
            for json in [r#"{"id":"demo"}"#, r#"{"id":"demo","license":"MIT"}"#] {
                let refused = made(typed("MIT"), &jar(("fabric.mod.json", json), &[(file, toml)]), false).err().unwrap();
                assert!(refused.contains(&format!("{file} says its license is")), "{refused}");
                let open = toml.replace("All Rights Reserved", "MIT");
                assert!(made(typed("MIT"), &jar(("fabric.mod.json", json), &[(file, &open)]), false).is_ok());
            }
        }
    }

    #[test]
    fn a_license_that_is_not_text_is_refused() {
        for license in [r#"{"id":"ARR"}"#, r#"[{"id":"ARR"}]"#, r#"{"id":"MIT"}"#, r#"{"MIT":""}"#, r#"["MIT",{}]"#, "5", "null"]
        {
            let json = format!(r#"{{"id":"demo","license":{license}}}"#);
            assert!(made(typed("MIT"), &jar(("fabric.mod.json", &json), &[]), false).is_err(), "{license}");
        }
        let mods = "[[mods]]\nmodId=\"demo\"\nlicense=\"All Rights Reserved\"\n";
        for toml in [mods.to_string(), format!("license=\"MIT\"\n{mods}")] {
            assert!(made(typed("MIT"), &jar(("META-INF/neoforge.mods.toml", &toml), &[]), false).is_err(), "{toml}");
        }
        let list = jar(("fabric.mod.json", r#"{"id":"demo","license":["MIT"]}"#), &[]);
        assert!(made(typed("MIT"), &list, false).is_ok());
    }

    const MIT: &str = "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the \"Software\"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the
following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT
LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO
EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE
USE OR OTHER DEALINGS IN THE SOFTWARE.";

    const BSD: &str = "Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS \"AS IS\" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.";

    const CLOSED: &str = "All Rights Reserved. Do not copy.";

    /// A Fabric mod with one class, its metadata's `license`, and these files.
    fn with_files<T: AsRef<[u8]>>(license: Option<&str>, files: &[(&str, T)]) -> Vec<u8> {
        let license = license.map(|l| format!(r#","license":"{l}""#)).unwrap_or_default();
        let json = format!(r#"{{"id":"demo","name":"Demo"{license}}}"#);
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let own = [("fabric.mod.json", json.as_bytes()), ("demo/Demo.class", b"")];
        for (name, bytes) in own.into_iter().chain(files.iter().map(|(n, b)| (*n, b.as_ref()))) {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn a_license_file_that_says_all_rights_reserved_is_refused() {
        let refused = |jar: &[u8], license: &str, private: bool, file: &str| {
            let library = Library::default();
            let report = check_file(&library, typed(license), jar, "demo-1.0.jar", Vec::new(), private).unwrap().checked.report;
            let said = format!("In the jar, {file} says \"all rights reserved\"");
            assert!(report.verdict == crate::Overall::CantPort && report.summary.starts_with(&said), "{}", report.summary);
            assert!(report.license.id == "All rights reserved" && !report.license.private && report.scan.is_none());
            assert_eq!(made(typed(license), jar, private).err(), Some(report.summary));
        };
        for stated in [None, Some("MIT")] {
            refused(&with_files(stated, &[("LICENSE", CLOSED)]), "MIT", false, "LICENSE");
        }
        refused(&with_files(None, &[("LICENSE", CLOSED)]), "LicenseRef-Custom", true, "LICENSE");
        let split = "Copyright 2020 Ana\r\nALL RIGHTS\r\n    RESERVED\r\n";
        for name in ["LICENSE.txt", "LICENSE_demo", "COPYING", "license.md", "LICENCE"] {
            refused(&with_files(None, &[(name, split)]), "MIT", false, name);
        }
        let assets = [("LICENSE", MIT), ("LICENSE_assets.txt", "All rights reserved")];
        refused(&with_files(None, &assets), "MIT", false, "LICENSE_assets.txt");
        refused(&with_files(None, &[("LICENSE", "MIT License\n\nAll rights reserved")]), "MIT", false, "LICENSE");
        let bundle = around(Some("MIT"), &with_files(None, &[("LICENSE", CLOSED)]));
        refused(&bundle, "MIT", false, "demo-core.jar's LICENSE");
    }

    #[test]
    fn other_license_files_are_not_judged() {
        let passes = |license: &str, files: &[(&str, &str)]| {
            let done = made(typed(license), &with_files(None, files), false);
            assert!(done.is_ok(), "{files:?}: {:?}", done.err());
        };
        for top in ["Copyright (c) 2020 Ana", "Copyright (c) 2020 Ana. All rights reserved."] {
            passes("MIT", &[("LICENSE", &format!("MIT License\n\n{top}\n\n{MIT}"))]);
        }
        passes("BSD-3-Clause", &[("LICENSE", &format!("Copyright (c) 2020, Ana\nAll rights reserved.\n\n{BSD}"))]);
        passes("MIT", &[]);
        passes("MIT", &[("LICENSE", "Made-up license text. ARR, says the pirate.")]);
        // Only license files, in the top folder.
        passes("MIT", &[("README.md", CLOSED), ("docs/LICENSE", CLOSED), ("LicenseScreen.class", CLOSED)]);
        // The mod has code and the bundled jar is another mod, so it isn't read: it has its own license.
        let other = jar(("fabric.mod.json", r#"{"id":"other"}"#), &[("LICENSE.txt", CLOSED)]);
        let around = with_files(None, &[("META-INF/jars/other.jar", other)]);
        assert!(made(typed("MIT"), &around, false).is_ok());
        // A part of the mod is read, so its license file counts.
        let part = jar(("fabric.mod.json", r#"{"id":"demo-common"}"#), &[("LICENSE.txt", CLOSED)]);
        let around = with_files(None, &[("META-INF/jars/common.jar", part)]);
        let refused = made(typed("MIT"), &around, false).err().unwrap();
        assert!(refused.contains("common.jar's LICENSE.txt"), "{refused}");
        // For a file Modrinth has, the license there counts.
        assert!(made(known("MIT"), &with_files(None, &[("LICENSE", CLOSED)]), false).is_ok());
    }

    #[test]
    fn a_license_file_in_utf_16_is_read_too() {
        let units: Vec<u16> = format!("\u{feff}{CLOSED}").encode_utf16().collect();
        let (little, big): (Vec<u8>, Vec<u8>) =
            (units.iter().flat_map(|u| u.to_le_bytes()).collect(), units.iter().flat_map(|u| u.to_be_bytes()).collect());
        assert!(crate::license::closed_text(&text(&little)) && crate::license::closed_text(&text(&big)));
        assert_eq!(text(CLOSED.as_bytes()), CLOSED);
    }

    #[test]
    fn a_local_project_names_no_page_and_no_file() {
        for (license, private) in [("MIT", false), ("LicenseRef-Custom", true)] {
            for target in Target::ALL {
                let build = builds::newest(target);
                let p = made_for(typed(license), &fabric(None), build, private).unwrap();
                for (name, bytes) in &p.project.files {
                    let text = String::from_utf8_lossy(bytes);
                    for wrong in ["modrinth.com", "Modrinth", "]()", "()\u{2c}", " ()", ", )", "demo-1.0.jar"] {
                        assert!(!text.contains(wrong), "{name} has {wrong:?}: {text}");
                    }
                }
                assert!(file(&p, "README.md").unwrap().contains("couldn't check this license"));
            }
        }
    }

    #[test]
    fn a_local_jar_over_a_limit_is_refused() {
        let long = format!(r#"{{"id":"demo","description":"{}"}}"#, "x".repeat(1 << 20));
        let refused = made(typed("MIT"), &jar(("fabric.mod.json", &long), &[]), false).err().unwrap();
        assert!(refused.contains("more than Hopper reads"), "{refused}");
    }

    #[test]
    fn an_obfuscated_local_jar_is_refused() {
        let class = |name: &str| {
            let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 3, 1, 0, name.len() as u8];
            c.extend(name.as_bytes());
            c.extend([7, 0, 1, 0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            c
        };
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("fabric.mod.json", o).unwrap();
        z.write_all(br#"{"id":"demo"}"#).unwrap();
        for name in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] {
            z.start_file(format!("{name}.class"), o).unwrap();
            z.write_all(&class(name)).unwrap();
        }
        let jar = z.finish().unwrap().into_inner();
        assert!(made(typed("MIT"), &jar, false).err().unwrap().contains("obfuscated"));
    }
}
