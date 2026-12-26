//! Hopper's checker for the browser. The page does the fetching (Modrinth lets any site ask for
//! a project, its versions and its files) and hands the answers here; this decides which file to
//! check and reads it with the same code the server runs (`hopper_core::mod_page`, `check`).
//! Built with `scripts/build_web.sh`; the server serves the result from `/web/`.

use hopper_core::builds::{self, Target};
use hopper_core::generate::{self, Source};
use hopper_core::library::Library;
use hopper_core::mod_page::{self, Resolved};
use wasm_bindgen::prelude::*;

/// A starter project: the zip's file name (`mymod-sunrise.zip`) and its bytes.
#[wasm_bindgen(getter_with_clone)]
pub struct Starter {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The biggest jar the page downloads, as on the server.
pub const MAX_JAR: u64 = 200 << 20;

fn err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

fn json(text: &str) -> Result<serde_json::Value, JsError> {
    serde_json::from_str(text).map_err(|_| err("Modrinth's answer wasn't readable"))
}

/// The project's slug or id from a Modrinth link or name, or undefined.
#[wasm_bindgen]
pub fn slug(target: &str) -> Option<String> {
    mod_page::slug(target).map(str::to_string)
}

/// Where to ask Modrinth about the project.
#[wasm_bindgen]
pub fn project_url(slug: &str) -> String {
    mod_page::project_url(slug)
}

/// The checker, holding the library (the JSON of `/api/library/full`).
#[wasm_bindgen]
pub struct Checker {
    library: Library,
}

#[wasm_bindgen]
impl Checker {
    #[wasm_bindgen(constructor)]
    pub fn new(library_json: &str) -> Result<Checker, JsError> {
        Ok(Checker { library: Library::from_json(library_json).map_err(err)? })
    }

    /// How many mappings the library has.
    pub fn entries(&self) -> usize {
        self.library.entries.len()
    }

    /// After the project's answer: `{"report": ...}` when its license stops the check (the
    /// finished report, nothing to download), else `{"versions_url": ...}`, the next thing to ask.
    /// `private` goes on past a license that allows a private port.
    pub fn start(&self, project: &str, slug: &str, game: Option<String>, private: bool) -> Result<String, JsError> {
        let game = game.filter(|g| !g.trim().is_empty());
        if game.as_deref().is_some_and(|g| !mod_page::game_ok(g)) {
            return Err(err("that isn't a Minecraft version"));
        }
        let p = mod_page::read_project(&json(project)?, slug).map_err(err)?;
        let out = match mod_page::stopped(&p, private) {
            Some(checked) => serde_json::json!({ "report": checked }),
            None => serde_json::json!({ "versions_url": mod_page::versions_url(&p, game.as_deref()) }),
        };
        Ok(out.to_string())
    }

    /// After the versions' answer: `{"file_url", "file_name", "version"}`, the jar to download.
    pub fn pick(&self, project: &str, slug: &str, versions: &str, game: Option<String>) -> Result<String, JsError> {
        let v = self.version(project, slug, versions, game)?.1;
        Ok(serde_json::json!({ "file_url": v.file_url, "file_name": v.file_name, "version": v.number }).to_string())
    }

    /// The report for the downloaded jar, as `/api/check` answers it.
    pub fn check(
        &self,
        project: &str,
        slug: &str,
        versions: &str,
        game: Option<String>,
        jar: &[u8],
        private: bool,
    ) -> Result<String, JsError> {
        let (p, v) = self.version(project, slug, versions, game)?;
        let slim = mod_page::slim(std::io::Cursor::new(jar)).map_err(err)?;
        let checked = mod_page::report(&self.library, &p, &v, &slim, private).map_err(err)?;
        serde_json::to_string(&checked).map_err(err)
    }

    /// The starter project for the downloaded jar, as a zip, for `target` (`horizon` or
    /// `sunrise`) pinned to `build` (a commit or its short form; when empty, the newest one for the Minecraft
    /// versions of the mod's file). No code
    /// is converted: that reads the mod's source, which the command line does.
    #[allow(clippy::too_many_arguments)] // JavaScript calls it with plain values
    pub fn port(
        &self,
        project: &str,
        slug: &str,
        versions: &str,
        game: Option<String>,
        jar: &[u8],
        target: &str,
        build: &str,
        private: bool,
    ) -> Result<Starter, JsError> {
        let (p, v) = self.version(project, slug, versions, game)?;
        let build = match Target::parse(target) {
            Some(t) if build.is_empty() => &builds::newest_for(t, &v.games).commit,
            _ => build,
        };
        make_starter(&self.library, &p, (jar, v.sha512.as_deref()), target, build, private).map_err(err)
    }

    fn version(
        &self,
        project: &str,
        slug: &str,
        versions: &str,
        game: Option<String>,
    ) -> Result<(mod_page::Project, mod_page::Version), JsError> {
        let game = game.filter(|g| !g.trim().is_empty());
        let raw = json(project)?;
        let p = mod_page::read_project(&raw, slug).map_err(err)?;
        match mod_page::plan(&raw, p, &json(versions)?, game.as_deref(), MAX_JAR).map_err(err)? {
            Resolved::Ready(p, v) => Ok((p, v)),
            Resolved::Stopped(..) => Err(err("the license stops the check")),
        }
    }
}

/// The starter project for project `p`'s jar (see [`Checker::port`]).
fn make_starter(
    library: &Library,
    p: &mod_page::Project,
    (jar, sha512): (&[u8], Option<&str>),
    target: &str,
    build: &str,
    private: bool,
) -> Result<Starter, String> {
    let for_game = Target::parse(target).ok_or("Hopper writes projects for Horizon or Sunrise.")?;
    let build = builds::find(for_game, build).ok_or_else(|| format!("That isn't a {} build Hopper knows.", for_game.name()))?;
    let url = format!("https://modrinth.com/mod/{}", p.slug);
    let why = format!(
        "This project was made on usehopper.dev, which doesn't read the mod's source code, so no code was converted. To have Hopper convert what it can from the source, run `hopper port {}` on Hopper's command line.",
        p.slug
    );
    let source = Source {
        title: &p.title,
        url: &url,
        license: &p.license,
        converted: None,
        unconverted: Some(&why),
        source_code: p.source_url.as_deref(),
        build,
        sha512,
        private,
    };
    let generated = generate::generate(library, &source, jar)?;
    let bytes = generated.zip()?;
    Ok(Starter { name: format!("{}-{}.zip", generated.id, for_game.id()), bytes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checker() -> Checker {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../library");
        let library = Library::load(&dir).unwrap();
        Checker::new(&serde_json::to_string(&library.entries).unwrap()).unwrap()
    }

    #[test]
    fn reads_the_library_as_the_server_sends_it() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../library");
        assert_eq!(checker().entries(), Library::load(&dir).unwrap().entries.len());
        assert_eq!(slug("https://modrinth.com/mod/sodium/versions").as_deref(), Some("sodium"));
    }

    #[test]
    fn an_open_license_asks_for_the_versions_and_a_closed_one_stops() {
        let c = checker();
        let open = r#"{"project_type":"mod","slug":"demo","title":"Demo","license":{"id":"MIT"}}"#;
        let step: serde_json::Value = serde_json::from_str(&c.start(open, "demo", Some("26.3".into()), false).unwrap()).unwrap();
        assert!(
            step["versions_url"].as_str().unwrap().contains("/project/demo/version?")
                && step["versions_url"].as_str().unwrap().contains("26.3")
        );
        let closed = r#"{"project_type":"mod","slug":"demo","title":"Demo","license":{"id":"ARR"}}"#;
        let step: serde_json::Value = serde_json::from_str(&c.start(closed, "demo", None, false).unwrap()).unwrap();
        assert_eq!(step["report"]["slug"], "demo");
        // Asking for a private port changes nothing for all rights reserved...
        let step: serde_json::Value = serde_json::from_str(&c.start(closed, "demo", None, true).unwrap()).unwrap();
        assert_eq!(step["report"]["slug"], "demo");
        // ...but goes on for a custom license, which stops otherwise.
        let custom = r#"{"project_type":"mod","slug":"demo","title":"Demo","license":{"id":"LicenseRef-Custom"}}"#;
        let step: serde_json::Value = serde_json::from_str(&c.start(custom, "demo", None, false).unwrap()).unwrap();
        assert_eq!(step["report"]["report"]["license"]["private"], true);
        let step: serde_json::Value = serde_json::from_str(&c.start(custom, "demo", None, true).unwrap()).unwrap();
        assert!(step["versions_url"].is_string());
    }
    #[test]
    fn makes_a_starter_project_without_converting() {
        use std::io::{Read, Write};
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        z.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(br#"{"id":"demo","name":"Demo","environment":"client"}"#).unwrap();
        let jar = z.finish().unwrap().into_inner();
        let project = r#"{"project_type":"mod","slug":"demo","title":"Demo","license":{"id":"MIT"}}"#;
        let versions = r#"[{"id":"abc123","version_number":"1.0","loaders":["fabric"],"game_versions":["26.3"],
            "files":[{"primary":true,"filename":"demo.jar","size":100,"url":"https://cdn.modrinth.com/data/x/demo.jar"}]}]"#;
        let c = checker();
        let starter = c.port(project, "demo", versions, None, &jar, "sunrise", "", false).unwrap();
        assert_eq!(starter.name, "demo-sunrise.zip");
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(starter.bytes)).unwrap();
        assert!(zip.by_name("demo/sunrise-mod.toml").is_ok());
        assert!(zip.by_name("demo/AGENTS.md").is_ok() && zip.by_name("demo/CLAUDE.md").is_ok());
        let mut readme = String::new();
        zip.by_name("demo/README.md").unwrap().read_to_string(&mut readme).unwrap();
        assert!(readme.contains("no code was converted") && readme.contains("hopper port demo"), "{readme}");
        // The report says which Minecraft versions the file is for, and the project's build plays one.
        let checked: serde_json::Value =
            serde_json::from_str(&c.check(project, "demo", versions, None, &jar, false).unwrap()).unwrap();
        assert_eq!(checked["games"], serde_json::json!(["26.3"]));
        let starter = c.port(project, "demo", versions, None, &jar, "horizon", "", false).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(starter.bytes)).unwrap();
        let mut manifest = String::new();
        zip.by_name("demo/horizon-mod.toml").unwrap().read_to_string(&mut manifest).unwrap();
        assert!(manifest.contains("game = \"26.3\""), "{manifest}");
        // A build Hopper doesn't know, or another game, is refused.
        let p = mod_page::Project {
            slug: "demo".into(),
            title: "Demo".into(),
            icon_url: None,
            license: "MIT".into(),
            source_url: None,
        };
        assert!(make_starter(&c.library, &p, (&jar, None), "horizon", "", false).is_ok());
        assert!(make_starter(&c.library, &p, (&jar, None), "horizon", "0000000", false).is_err());
        assert!(make_starter(&c.library, &p, (&jar, None), "forge", "", false).is_err());
        // So is a license that stops porting, even when a private port is asked for.
        let closed = mod_page::Project { license: "LicenseRef-All-Rights-Reserved".into(), ..p.clone() };
        assert!(make_starter(&c.library, &closed, (&jar, None), "horizon", "", false).is_err());
        assert!(make_starter(&c.library, &closed, (&jar, None), "horizon", "", true).is_err());
    }

    #[test]
    fn makes_a_private_port_for_a_custom_license() {
        use std::io::{Read, Write};
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("fabric.mod.json", o).unwrap();
        z.write_all(br#"{"id":"demo","name":"Demo","environment":"client"}"#).unwrap();
        z.start_file("assets/demo/lang/en_us.json", o).unwrap();
        z.write_all(br#"{"key.demo.go":"Go"}"#).unwrap();
        z.start_file("LICENSE", o).unwrap();
        z.write_all(b"Custom license text").unwrap();
        let jar = z.finish().unwrap().into_inner();
        let c = checker();
        let p = mod_page::Project {
            slug: "demo".into(),
            title: "Demo".into(),
            icon_url: None,
            license: "LicenseRef-Custom".into(),
            source_url: None,
        };
        assert!(make_starter(&c.library, &p, (&jar, None), "horizon", "", false).is_err());
        let starter = make_starter(&c.library, &p, (&jar, None), "horizon", "", true).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(starter.bytes)).unwrap();
        // Nothing copied from the mod.
        assert!(zip.by_name("demo/LICENSE").is_err());
        assert!(zip.by_name("demo/assets/demo/lang/en_us.json").is_err());
        let mut read = |name: &str| {
            let mut s = String::new();
            zip.by_name(name).unwrap().read_to_string(&mut s).unwrap();
            s
        };
        let readme = read("demo/README.md");
        assert!(readme.contains("Private port: for your own use only"), "{readme}");
        assert!(read("demo/AGENTS.md").contains("This is a private port"));
        assert!(read("demo/horizon-mod.toml").contains("Private port of Demo"));
    }
}
