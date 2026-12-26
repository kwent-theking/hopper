//! Hopper on the command line: `hopper check` reports what of a Fabric or NeoForge mod maps to Horizon (or
//! Sunrise); `hopper port` also writes a starting Horizon (or Sunrise) project for it.

mod worker;

use hopper_core::library::{Library, Status};
use hopper_core::{Overall, Report, counted};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Jars larger than this aren't downloaded.
const MAX_JAR: u64 = 200 << 20;

const USAGE: &str = "\
Usage: hopper check <modrinth link | slug | file.jar> [options]
       hopper port <modrinth link | slug | file.jar> --out <folder> [options]
       hopper convert <folder of Java source> [--json]
       hopper builds                    the Horizon builds and Sunrise SDKs `port --build` can target

Options:
  --out <folder>      where `port` writes the project (must not exist yet)
  --license <SPDX>    the license of a local jar, for one Modrinth doesn't have (it must be the
                      license the jar states, when it states one)
  --yes               `port` a jar Modrinth doesn't have without asking first (Hopper still asks
                      when a mod with the same id has another license on Modrinth)
  --game <version>    check the newest Fabric (else NeoForge) file for this Minecraft version
                      (not used for a local jar)
  --target <game>     the game to check or port for: horizon (the default) or sunrise
  --build <commit>    the build `port` targets (default: the newest one for the Minecraft version
                      of the mod's file; `builds` lists them)
  --library <dir>     the library folder (default: ./library, or the repo's)
  --json              print the report as JSON
  --all               list every unknown class, not just the first 15
  --private           for a mod with a custom license: check it and write a private port,
                      for your own use only (read its license first; nothing is copied from it)";

struct Args {
    port: bool,
    convert: bool,
    out: Option<PathBuf>,
    target: String,
    license: Option<String>,
    game: Option<String>,
    build: Option<String>,
    /// The game `check` answers for and `port` writes a project for.
    for_game: hopper_core::builds::Target,
    library: Option<PathBuf>,
    json: bool,
    all: bool,
    private: bool,
    yes: bool,
}

fn args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let (port, convert) = match it.next().as_deref() {
        Some("check") => (false, false),
        Some("port") => (true, false),
        Some("convert") => (false, true),
        _ => return Err(USAGE.into()),
    };
    let mut a = Args {
        port,
        convert,
        out: None,
        target: String::new(),
        license: None,
        game: None,
        build: None,
        for_game: hopper_core::builds::Target::Horizon,
        library: None,
        json: false,
        all: false,
        private: false,
        yes: false,
    };
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--license" => a.license = Some(value()?),
            "--game" => a.game = Some(value()?),
            "--build" => a.build = Some(value()?),
            "--target" => {
                let v = value()?;
                a.for_game = hopper_core::builds::Target::parse(&v).ok_or(format!("--target: {v} isn't horizon or sunrise"))?;
            }
            "--out" => a.out = Some(value()?.into()),
            "--library" => a.library = Some(value()?.into()),
            "--json" => a.json = true,
            "--all" => a.all = true,
            "--private" => a.private = true,
            "--yes" => a.yes = true,
            s if s.starts_with("--") => return Err(format!("unknown option {s}\n\n{USAGE}")),
            s => a.target = s.to_string(),
        }
    }
    if a.target.is_empty() {
        return Err(USAGE.into());
    }
    Ok(a)
}

/// `./library`, or the repo's `library/` above the executable (for `cargo run`).
fn library_dir(given: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = given {
        return dir;
    }
    let here = PathBuf::from("library");
    if here.is_dir() {
        return here;
    }
    let exe = std::env::current_exe().unwrap_or_default();
    exe.ancestors().map(|d| d.join("library")).find(|d| d.is_dir()).unwrap_or(here)
}

/// Prints a report made for `game` (see [`Report::for_game`]).
fn print(title: &str, file: Option<&str>, report: &Report, game: hopper_core::builds::Target, all: bool) {
    println!("{title}");
    if let Some(f) = file {
        println!("  file: {f}");
    }
    println!();
    let l = &report.license;
    let id = if l.id.is_empty() { "none" } else { &l.id };
    println!("License: {id} ({:?})", l.verdict);
    println!("  {}", l.reason);
    if let Some(s) = &report.scan {
        println!();
        println!("Loader: {}", s.loader.name());
        println!(
            "Size: {}, {}, side: {}",
            counted(s.classes, "class", "classes"),
            counted(s.mixins, "mixin", "mixins"),
            s.environment
        );
        if !s.bundled_read.is_empty() {
            println!("  read from bundled jars: {}", s.bundled_read.join(", "));
        }
        let unread = s.bundled_unread();
        if !unread.is_empty() {
            println!("  bundles (not checked): {}", unread.join(", "));
        }
        if !s.bundled_maybe.is_empty() {
            println!("  part of this mod may not have been read: {}", s.bundled_maybe.join(", "));
        }
        if s.obfuscated {
            println!("  obfuscated");
        }
        if !s.requires.is_empty() {
            let ids: Vec<String> =
                s.requires.iter().map(|r| if r.known { r.id.clone() } else { format!("{} (not checked)", r.id) }).collect();
            println!("  requires other mods: {}", ids.join(", "));
        }
        if !s.optional_code.is_empty() {
            let from: Vec<&str> = s.optional_code.iter().map(|o| o.package.as_str()).collect();
            println!("  optional support for {} (not counted)", from.join(", "));
        }
        if !s.other_code.is_empty() {
            let from: Vec<String> = s
                .other_code
                .iter()
                .map(|o| format!("{} ({})", o.package, hopper_core::counted(o.classes.len(), "class", "classes")))
                .collect();
            println!("  uses code Hopper didn't read, from another mod or a jar inside this one: {}", from.join(", "));
        }
        println!();
        println!("Maps to {}:", game.name());
        if s.mapped.is_empty() {
            println!("  nothing yet");
        }
        for m in &s.mapped {
            let tag = match m.status {
                Status::Direct => "direct ",
                Status::Partial => "partial",
                Status::Missing => "MISSING",
            };
            println!("  [{tag}] {} -> {}{}", m.fabric, m.horizon, if m.via == "mixin" { " (mixin)" } else { "" });
            if m.status != Status::Direct {
                println!("            {}", m.notes);
            }
        }
        let shown = if all { s.unknown.len() } else { 15.min(s.unknown.len()) };
        println!();
        println!("Not in the library yet: {}", counted(s.unknown.len(), "class", "classes"));
        for u in &s.unknown[..shown] {
            let members = if u.members.is_empty() { "used as a type".to_string() } else { u.members.join(", ") };
            println!("  {} ({members})", u.class);
        }
        if shown < s.unknown.len() {
            println!("  ... and {} more (--all lists them)", s.unknown.len() - shown);
        }
        if !s.unknown_mixins.is_empty() {
            println!();
            println!("Mixin targets not in the library yet:");
            for m in &s.unknown_mixins {
                println!("  {m}");
            }
        }
        if !s.compat_mixins.is_empty() {
            println!();
            println!("Mixins into other mods (not counted; only needed next to those mods):");
            for m in &s.compat_mixins {
                println!("  {m}");
            }
        }
    }
    println!();
    let verdict = match report.verdict {
        Overall::Easy => "easy",
        Overall::Partial => "partial",
        Overall::NeedsAPerson => "hard",
        Overall::CantPort => "can't port",
    };
    println!("Verdict: {verdict}");
    println!("  {}", report.summary);
}

fn run() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("builds") {
        for t in hopper_core::builds::Target::ALL {
            println!("{} (--target {}):", t.name(), t.id());
            for b in hopper_core::builds::all(t).iter().rev() {
                let newest = if std::ptr::eq(b, hopper_core::builds::newest(t)) { "  (newest)" } else { "" };
                println!("  {}  {}  Minecraft {}{newest}", b.short(), b.label(), b.game);
            }
        }
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("worker") {
        let mut it = std::env::args().skip(2);
        let jars = it.next().ok_or("worker needs the folder for the jars it keeps")?;
        let library = Library::load(&library_dir(it.next().map(PathBuf::from)))?;
        return worker::run(&library, Path::new(&jars), MAX_JAR);
    }
    let a = args()?;
    let dir = library_dir(a.library.clone());
    let library = Library::load(&dir)?;
    if a.port {
        return port(&library, &a);
    }
    if a.convert {
        return convert(&library, Path::new(&a.target), a.json);
    }
    let (title, file, report) = if let Some(file) = local_jar(&a.target)? {
        let local = check_local(&library, file, &a)?;
        // Not in the way of `--json`.
        if let Some(warning) = local.same_id.as_ref().map(copy_warning) {
            eprintln!("{warning}\n");
        }
        (local.checked.title, local.checked.file, local.checked.report)
    } else {
        let c = hopper_core::modrinth::fetch(&library, &a.target, a.game.as_deref(), MAX_JAR, a.private)?.checked;
        (c.title, c.file, c.report)
    };
    let report = report.for_game(a.for_game);
    if a.json {
        println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
    } else {
        print(&title, file.as_deref(), &report, a.for_game, a.all);
    }
    Ok(())
}

/// The file `target` names, when it is a jar on this computer rather than a Modrinth link or name. An
/// error when it can only be a file, and there is none.
fn local_jar(target: &str) -> Result<Option<&Path>, String> {
    let path = Path::new(target);
    let jar = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("jar"));
    if target.contains("modrinth.com/") || !(jar || target.contains(['/', '\\'])) {
        return Ok(None);
    }
    if !path.is_file() {
        return Err(format!("{target}: there is no such file. Check its name and folder."));
    }
    if jar { Ok(Some(path)) } else { Err(format!("{target} isn't a .jar file")) }
}

/// Reads and checks a jar on this computer, for `check` and `port` alike.
fn check_local(library: &Library, file: &Path, a: &Args) -> Result<hopper_core::port::Local, String> {
    if std::fs::metadata(file).is_ok_and(|m| m.len() > MAX_JAR) {
        return Err(format!("{} is larger than Hopper reads ({} MB)", file.display(), MAX_JAR >> 20));
    }
    let jar = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    hopper_core::port::check_jar(library, &jar, &name, a.license.as_deref(), a.private)
}

/// For a jar Modrinth doesn't have, but whose mod id is a mod there.
fn copy_warning(on: &hopper_core::modrinth::Project) -> String {
    let license = if on.license.is_empty() { "no license" } else { &on.license };
    let counts = if hopper_core::license::check(&on.license).verdict == hopper_core::license::Verdict::Stop {
        "Hopper doesn't port that mod: if this file is a copy of it, or a changed one, don't port it."
    } else {
        "If this file is a copy of it, or a changed one, that license counts."
    };
    format!(
        "Modrinth has a mod with the same id: {} (https://modrinth.com/mod/{}), license: {license}. {counts}",
        on.title, on.slug
    )
}

/// What `port` says about a `--game` given with a jar on this computer, where it does nothing.
fn unused_game(target: &str, game: Option<&str>) -> Option<&'static str> {
    game.and(local_jar(target).ok().flatten())
        .map(|_| "--game isn't used for a jar on your computer: it picks a version on Modrinth. Hopper ports the jar as it is.")
}

/// For a jar Modrinth doesn't have: says what Hopper couldn't check, and asks before anything is
/// written. It allows nothing: a license that stops porting was refused before this. `--yes` doesn't
/// answer for a mod with the same id and another license on Modrinth.
fn confirm(report: &Report, same_id: Option<&hopper_core::modrinth::Project>, yes: bool) -> Result<(), String> {
    println!("This mod comes from a file on your computer, and Modrinth doesn't have that file.\n");
    println!("  * You say its license is {}. Hopper couldn't check that: make sure it is right.", report.license.id);
    if let Some(on) = same_id {
        println!("  * {}", copy_warning(on));
    }
    println!("  * Don't publish the port unless that license allows it.");
    println!("  * If you publish it, that is your responsibility, not Hopper's.\n");
    if yes && same_id.is_none_or(|on| on.license.eq_ignore_ascii_case(&report.license.id)) {
        return Ok(());
    }
    print!("Write the project? [y/N] ");
    std::io::Write::flush(&mut std::io::stdout()).map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    println!();
    if answer.trim().eq_ignore_ascii_case("y") { Ok(()) } else { Err("Nothing was written.".into()) }
}

/// `hopper convert`: what the converter makes of a folder of Java source, to try rules on.
fn convert(library: &Library, dir: &Path, json: bool) -> Result<(), String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "java") {
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                let path = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                files.push(hopper_core::convert::JavaFile { path, text });
            }
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let c = hopper_core::convert::convert(library, &files, &hopper_core::generate::key_id);
    if json {
        let hooks: serde_json::Map<String, serde_json::Value> = c
            .hooks
            .iter()
            .map(|(h, blocks)| {
                (h.clone(), blocks.iter().map(|b| serde_json::json!({ "file": b.file, "lines": b.lines })).collect())
            })
            .collect();
        let out = serde_json::json!({ "statements": c.statements, "converted": c.converted, "kept": c.kept, "key_defaults": c.key_defaults, "hooks": hooks, "classes": c.classes.files });
        println!("{}", serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?);
        return Ok(());
    }
    for (hook, blocks) in &c.hooks {
        for b in blocks {
            println!("{hook} (from {}):", b.file);
            for l in &b.lines {
                println!("    {l}");
            }
            println!();
        }
    }
    for (name, code) in &c.classes.files {
        println!("src/classes/{name}.rs:\n{code}");
    }
    println!("{} of {} statements converted, from {} Java files.", c.converted, c.statements, files.len());
    println!("{} methods of the mod's own classes, with {} statements.", c.classes.methods, c.classes.statements);
    Ok(())
}

/// `hopper port`: checks the mod, then writes the project.
fn port(library: &Library, a: &Args) -> Result<(), String> {
    let out = a.out.as_ref().ok_or("port needs --out <folder>")?;
    if out.exists() {
        return Err(format!("{} already exists", out.display()));
    }
    let named = match a.build.as_deref() {
        Some(name) => Some(
            hopper_core::builds::find(a.for_game, name)
                .ok_or(format!("--build: not a {} build Hopper knows (run `hopper builds`)", a.for_game.name()))?,
        ),
        None => None,
    };
    // Without --build, the newest one for the Minecraft versions of the mod's file.
    let build = |games: &[String]| named.unwrap_or_else(|| hopper_core::builds::newest_for(a.for_game, games));
    if let Some(note) = unused_game(&a.target, a.game.as_deref()) {
        println!("{note}\n");
    }
    let local = local_jar(&a.target)?;
    let ported = match local {
        Some(file) => hopper_core::port::port_jar(library, check_local(library, file, a)?, build)?,
        None => hopper_core::port::port(library, &a.target, a.game.as_deref(), build, MAX_JAR, a.private)?,
    };
    if ported.unverified {
        confirm(&ported.checked.report, ported.same_id.as_ref(), a.yes)?;
    } else if local.is_some() {
        println!("Modrinth has this exact file, so Hopper ports it as from https://modrinth.com/mod/{}\n", ported.checked.slug);
        if a.license.is_some() {
            println!("--license isn't used for it: the license on Modrinth counts.\n");
        }
    }
    let (c, project) = (ported.checked, &ported.project);
    for (path, bytes) in &project.files {
        let path = out.join(path);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    print(&c.title, c.file.as_deref(), &c.report.for_game(a.for_game), a.for_game, false);
    println!();
    if let Some(note) = &ported.source_note {
        println!("{note}");
    }
    let build = build(&c.games);
    println!("The project is for {} {}, which plays Minecraft {}.", a.for_game.name(), build.label(), build.game);
    if !build.fits(&c.games) {
        println!("The mod's file is for Minecraft {}: some of its code may not match that build.", c.games.join(", "));
    }
    println!("Wrote {} ({} files) to {}. Start with its README.md.", project.id, project.files.len(), out.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_with_a_local_jar_is_said_to_be_unused() {
        let jar = std::env::temp_dir().join(format!("hopper-game-test-{}.jar", std::process::id()));
        std::fs::write(&jar, "").unwrap();
        let local = jar.to_str().unwrap();
        let (with, without) = (unused_game(local, Some("26.3")), unused_game(local, None));
        std::fs::remove_file(&jar).unwrap();
        assert!(with.is_some_and(|m| m.contains("--game isn't used")));
        assert_eq!(without, None);
        // On Modrinth it picks the version.
        assert_eq!(unused_game("commandkeys", Some("26.3")), None);
    }

    #[test]
    fn a_mod_with_the_same_id_that_hopper_refuses_is_said_to_be_refused() {
        let on = |license: &str| hopper_core::modrinth::Project {
            slug: "demo".into(),
            title: "Demo".into(),
            icon_url: None,
            license: license.into(),
            source_url: None,
        };
        for closed in ["", "ARR", "LicenseRef-Polyform-Shield-1.0.0", "CC-BY-NC-4.0"] {
            assert!(copy_warning(&on(closed)).contains("Hopper doesn't port that mod"), "{closed}");
        }
        assert!(copy_warning(&on("MIT")).ends_with("that license counts."));
    }

    #[test]
    fn a_file_that_is_not_there_is_not_looked_up_on_modrinth() {
        for target in ["mymod-1.0.jar", "MYMOD.JAR", "./mymod", "mods/mymod.zip", "mods\\mymod.jar"] {
            assert!(local_jar(target).unwrap_err().contains("no such file"), "{target}");
        }
        for target in ["commandkeys", "fabric-api", "https://modrinth.com/mod/commandkeys", "modrinth.com/mod/odd.jar"] {
            assert_eq!(local_jar(target), Ok(None), "{target}");
        }
        let jar = std::env::temp_dir().join(format!("HOPPER-NAME-TEST-{}.JAR", std::process::id()));
        std::fs::write(&jar, "").unwrap();
        let found = local_jar(jar.to_str().unwrap()).map(|f| f.is_some());
        std::fs::remove_file(&jar).unwrap();
        assert_eq!(found, Ok(true));
    }
}
