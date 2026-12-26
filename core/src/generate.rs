//! The generator: a starting Horizon or Sunrise mod project for a Fabric or NeoForge mod the license lets Hopper port.
//!
//! It writes the manifest, the crate, a `Hooks` impl with one method per hook the library maps
//! the mod's Fabric or NeoForge code to (each with TODOs saying what went there), the key mappings its lang
//! file names, the original's lang file and license, and a README listing what wasn't ported.
//! It ports no logic: the project builds, but does nothing until the TODOs are done.

use crate::builds::{self, Build, Target};
use crate::library::{Entry, Library, Status};
use crate::license::Verdict;
use crate::limits::{Limits, MAX_FILE};
use crate::{Mapped, Scan};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Cursor;

/// Where the project's files come from, besides the jar.
pub struct Source<'a> {
    /// The mod's name and page, for credits. No page (empty) for a jar that isn't on Modrinth: its
    /// license is then only what the person said.
    pub title: &'a str,
    pub url: &'a str,
    /// Its SPDX license id.
    pub license: &'a str,
    /// What the converter made of the mod's source code, and where that code is.
    pub converted: Option<(&'a Converted, &'a str)>,
    /// Why no code was converted, when `converted` is none: written in the README.
    pub unconverted: Option<&'a str>,
    /// Where the mod's public source code is, when its page links it: for `AGENTS.md`.
    pub source_code: Option<&'a str>,
    /// The build the project targets: a Horizon build or a Sunrise SDK (`build.target`).
    pub build: &'a Build,
    /// The hash of the mod's jar, as Modrinth has it, when it does: the port can use the files in it.
    pub sha512: Option<&'a str>,
    /// A private port, for the person's own use: the license stops porting but allows asking
    /// (see [`crate::license::LicenseCheck::private`]). Nothing from the mod is copied in: no
    /// language file, no license file, no converted code.
    pub private: bool,
}

/// Code converted for one hook, from one listener.
#[derive(Clone, Debug)]
pub struct Block {
    /// The Java file it came from.
    pub file: String,
    /// The Rust lines, indented from the hook body's level.
    pub lines: Vec<String>,
}

/// The mod's own classes that need little of the game, in Rust.
#[derive(Debug, Clone, Default)]
pub struct Classes {
    /// Their files in `src/classes/`, by the name of the module.
    pub files: Vec<(String, String)>,
    /// They keep values while the game runs, which needs `Kept`.
    pub keeps: bool,
    /// They draw, which needs `Graphics`.
    pub draws: bool,
    /// How many Java statements became Rust.
    pub statements: usize,
    /// How many methods did, and how many of the same classes stay Java.
    pub methods: usize,
    pub left: usize,
}

/// What the converter made of a mod's Java source (see `convert`).
#[derive(Clone, Debug, Default)]
pub struct Converted {
    /// The mod's own classes that need little of the game.
    pub classes: Classes,
    /// Hook name → the code converted for it.
    pub hooks: BTreeMap<String, Vec<Block>>,
    /// Hook name → the code a Sunrise project has there instead, where Sunrise does it another
    /// way (client commands carry their code); an empty list: no such hook on Sunrise.
    pub sunrise: BTreeMap<String, Vec<Block>>,
    /// Lang key of a key mapping (`key.showfps.open_config`) → its default key (`key.keyboard.n`).
    pub key_defaults: BTreeMap<String, String>,
    /// The lang keys of the key mappings the source makes, whatever they start with.
    pub keys: BTreeSet<String>,
    /// The mod's own variables that the code uses: their names, and their declarations.
    pub variables: Vec<(String, String)>,
    /// The options of the mod's config that Horizon has settings for.
    pub settings: Vec<Setting>,
    /// Java statements seen inside listeners, and how many became Rust.
    pub statements: usize,
    pub converted: usize,
    /// Java statements in the listeners of events without rules, which are in their hooks as Java.
    pub kept: usize,
}

/// An option of the mod's config, as a setting of the port.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub key: String,
    /// What it is called, where the mod's lang file has no name for it.
    pub label: String,
    /// The lang keys its name may have, or how they end.
    pub lang: Vec<String>,
    pub kind: SettingKind,
    /// The Java class and field.
    pub java: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingKind {
    Toggle(bool),
    Range { min: f64, max: f64, step: f64, default: f64 },
    Choice { options: Vec<String>, default: usize },
}

/// The id a key mapping is registered under: `key.<mod>.main.edit` becomes `main_edit`, unique
/// and a plain id.
pub fn key_id(lang_key: &str) -> String {
    let rest = lang_key.strip_prefix("key.").unwrap_or(lang_key);
    let rest = rest.split_once('.').map_or(rest, |(_, r)| r);
    rest.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect()
}

/// A lang file without its comments: Minecraft skips them, but the games' mod tools want plain JSON. Left as
/// it is when it is plain already, or still isn't without them.
fn plain_lang(lang: Vec<u8>) -> Vec<u8> {
    let json = |text: &str| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(text).is_ok();
    let Ok(text) = std::str::from_utf8(&lang) else { return lang };
    if json(text) {
        return lang;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text.trim_start_matches('\u{feff}');
    while let Some(c) = rest.chars().next() {
        let len = if c == '"' {
            // A string, to its closing quote: `//` inside one is text.
            let mut escaped = false;
            let end = rest[1..].find(|c| {
                let closes = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                closes
            });
            let len = end.map_or(rest.len(), |i| i + 2);
            out.push_str(&rest[..len]);
            len
        } else if c == '#' || rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if let Some(comment) = rest.strip_prefix("/*") {
            comment.find("*/").map_or(rest.len(), |i| i + 4)
        } else {
            out.push(c);
            c.len_utf8()
        };
        rest = &rest[len..];
    }
    if json(&out) { out.into_bytes() } else { lang }
}

/// The generated files: paths relative to the project folder, and their contents.
pub struct Project {
    pub id: String,
    pub files: Vec<(String, Vec<u8>)>,
}

impl Project {
    /// The project's files in a zip, under a folder named after the mod.
    pub fn zip(&self) -> Result<Vec<u8>, String> {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (path, bytes) in &self.files {
            zip.start_file(format!("{}/{path}", self.id), options).map_err(|e| e.to_string())?;
            zip.write_all(bytes).map_err(|e| e.to_string())?;
        }
        Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
    }
}

fn hook_signatures(target: Target) -> BTreeMap<&'static str, &'static str> {
    target.hooks().iter().map(|(n, s)| (n.as_str(), s.as_str())).collect()
}

/// Whether a mod for `environment` can have the hook with this signature: the game refuses to start with a
/// `side = "server"` mod that listens to a client hook. The ones given a `ClientHost` are told apart; the
/// client's few `register_*` hooks without one map from classes a server doesn't have.
fn side_fits(environment: &str, sig: &str) -> bool {
    environment != "server" || !sig.contains("ClientHost")
}

/// The `host.x` and `draw.x` functions a line of Rust calls, the handle methods a library answer
/// names (`LevelRef::is_village`, as `level_is_village`), and the API constructors Hopper writes
/// that a target may not have (`Command::new` alone, Horizon's way: Sunrise's commands carry
/// their code, `Command::new(...).executes_client(...)`). The names are those of a build's
/// `lacks` list (scripts/sdk_names.py).
fn calls(line: &str) -> impl Iterator<Item = String> + '_ {
    let api =
        ["Command::new"].into_iter().filter(move |n| line.contains(&format!("{n}(")) && !line.contains(".executes_client("));
    ["host.", "draw."]
        .into_iter()
        .flat_map(move |prefix| {
            line.match_indices(prefix).filter_map(move |(i, _)| {
                let name = leading_name(&line[i + prefix.len()..]);
                (!name.is_empty()).then(|| name.to_string())
            })
        })
        .chain(line.match_indices("::").flat_map(move |(i, _)| handle_method(&line[..i], &line[i + 2..])))
        .chain(api.map(str::to_string))
}

/// The identifier `text` starts with.
fn leading_name(text: &str) -> &str {
    &text[..text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(text.len())]
}

/// `LevelRef::is_village`, split at its `::`, as `level_is_village`: the handle's name in snake
/// case (without `Ref`) before the method's. The path comes with it, for a method whose name a
/// hook has too (`PlayerRef::swap_hands`, newer than the hook `player_swap_hands`): a `lacks` list
/// has those by path. Nothing for any other path, such as `Command::new`.
fn handle_method(before: &str, after: &str) -> Vec<String> {
    let start = before.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    let kind = &before[start..];
    if !["Ref", "Key", "Ticket"].iter().any(|end| kind.ends_with(end)) {
        return vec![];
    }
    let method = leading_name(after);
    if !method.starts_with(|c: char| c.is_ascii_lowercase()) {
        return vec![];
    }
    let mut name = String::new();
    for c in kind.strip_suffix("Ref").unwrap_or(kind).chars() {
        if c.is_ascii_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.push(c.to_ascii_lowercase());
    }
    vec![format!("{name}_{method}"), format!("{kind}::{method}")]
}

/// The converted code as it is written for `target`: on Sunrise, its own code where it does it
/// another way, and key mappings read through the mapping's reference.
fn for_build(c: &Converted, target: Target) -> Converted {
    let mut out = Converted { sunrise: BTreeMap::new(), ..c.clone() };
    if target == Target::Sunrise {
        for (hook, blocks) in &c.sunrise {
            if blocks.is_empty() {
                out.hooks.remove(hook);
            } else {
                out.hooks.insert(hook.clone(), blocks.clone());
            }
        }
        for line in out.hooks.values_mut().flatten().flat_map(|b| &mut b.lines) {
            *line = sunrise_keys(line).replace("host.set_setting(ID, ", "host.set_setting(");
            if line.trim() == "host.open_mod_settings(ID);" {
                let indent = &line[..line.len() - line.trim_start().len()];
                *line = format!("{indent}// TODO: open the mod's settings page. Sunrise has no function for it.");
            }
        }
    }
    out
}

/// Horizon's `host.consume_click(ID, "x")` and `host.is_down(ID, "x")`, the Sunrise way: the
/// host gives a reference to the mapping, which answers for itself.
fn sunrise_keys(line: &str) -> String {
    let mut out = line.to_string();
    for method in ["consume_click", "is_down"] {
        let from = format!("host.{method}(ID, ");
        while let Some(i) = out.find(&from) {
            let rest = &out[i + from.len()..];
            let Some(end) = rest.find(')') else { break };
            out = format!(
                "{}host.mod_key_mapping(ID, {}).and_then(|k| k.{method}(host)).unwrap_or(false){}",
                &out[..i],
                &rest[..end],
                &rest[end + 1..]
            );
        }
    }
    out
}

/// The hooks and host functions the finished port needs: the ones the library maps the
/// original to, and the ones the converted code calls.
fn needed(scan: &Scan, entries: &BTreeMap<&str, &Entry>, converted: Option<&Converted>, target: Target) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for m in &scan.mapped {
        let Some(e) = entries.get(m.entry.as_str()) else { continue };
        let on = e.on(target);
        names.extend(on.hook.map(str::to_string));
        names.extend(on.host.into_iter().flat_map(calls));
    }
    if let Some(c) = converted {
        names.extend(c.hooks.keys().cloned());
        names.extend(c.hooks.values().flatten().flat_map(|b| &b.lines).flat_map(|l| calls(l)));
    }
    names
}

/// What a converted block calls that `build` doesn't have yet.
fn too_new(block: &Block, build: &Build) -> Vec<String> {
    let mut out: Vec<String> = block.lines.iter().flat_map(|l| calls(l)).filter(|n| !build.has(n)).collect();
    out.sort();
    out.dedup();
    out
}

/// A Horizon mod id: `[a-z0-9_]{1,64}`.
fn horizon_id(fabric_id: &str) -> String {
    let id: String = fabric_id.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    let id = id.trim_matches('_').chars().take(64).collect::<String>();
    if id.is_empty() { "ported_mod".into() } else { id }
}

fn pascal(id: &str) -> String {
    let s: String = id
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            c.next().map(|f| f.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default()
        })
        .collect();
    if s.starts_with(|c: char| c.is_ascii_digit()) { format!("Mod{s}") } else { s }
}

/// A TOML basic string.
pub(crate) fn toml_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Why a private port has no converted code: written in its README.
const PRIVATE_UNCONVERTED: &str =
    "This is a private port, so Hopper didn't read or convert the mod's source code: write the logic from what the TODOs say.";

/// `name` as a link to its page, or alone when it has none.
fn link(name: &str, url: &str) -> String {
    if url.is_empty() { name.to_string() } else { format!("[{name}]({url})") }
}

/// One line of a `//` comment: no line breaks.
fn comment_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a jar's metadata file says.
pub(crate) fn metadata(jar: &[u8]) -> Result<crate::meta::Meta, String> {
    let limits = Limits::default();
    let mut zip = limits.open(Cursor::new(jar))?;
    let mut files = crate::meta::Files::default();
    for name in ["fabric.mod.json", "META-INF/neoforge.mods.toml", "META-INF/MANIFEST.MF"] {
        if let Some(bytes) = zip.by_name(name).ok().and_then(|f| limits.metadata(name, f).ok()) {
            files.add(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    crate::meta::read(&files)
}

/// Generates the project. Refuses a license that stops porting (unless it allows a private
/// port and one was asked for), and an obfuscated mod.
pub fn generate(library: &Library, source: &Source, jar: &[u8]) -> Result<Project, String> {
    let license = crate::license::check(source.license);
    let private = license.verdict == Verdict::Stop && source.private && license.private;
    if license.verdict == Verdict::Stop && !private {
        return Err(license.reason);
    }
    let converted = if private { None } else { source.converted.map(|(c, from)| (for_build(c, source.build.target), from)) };
    let source = &Source {
        converted: converted.as_ref().map(|(c, from)| (c, *from)),
        unconverted: if private { Some(PRIVATE_UNCONVERTED) } else { source.unconverted },
        private,
        ..*source
    };
    let scan = crate::scan(library, jar).map_err(|e| e.0)?;
    if scan.obfuscated {
        return Err("This mod is obfuscated, so Hopper doesn't port it.".into());
    }

    // The scan already read it, so this succeeds; its environment also knows NeoForge's `@Mod(dist)`.
    let mut meta = metadata(jar)?;
    let limits = Limits::default();
    let mut zip = limits.open(Cursor::new(jar))?;
    meta.environment = scan.environment.clone();
    let own_code = !crate::mod_page::classes(jar)?.is_empty();
    let original = source.sha512.filter(|_| !private).and_then(|sha512| {
        let original = crate::original::original(zip.file_names(), own_code, source.build)?;
        Some((original.manifest(&meta.id, &meta.version, sha512)?, original.readme(source.build.target)))
    });
    let mut read = |name: &str| -> Option<Vec<u8>> { limits.unpack(zip.by_name(name).ok()?, MAX_FILE).ok() };
    let lang = read(&format!("assets/{}/lang/en_us.json", meta.id)).map(plain_lang);
    let license_text = ["LICENSE", "LICENSE.txt", "LICENSE.md", "COPYING", "COPYING.txt"]
        .iter()
        .find_map(|n| read(n))
        .or_else(|| read(&format!("LICENSE_{}", meta.id)));
    limits.check()?;

    let id = horizon_id(&meta.id);
    let name = if meta.name.is_empty() { source.title.to_string() } else { meta.name.clone() };
    let side = match meta.environment.as_str() {
        "client" => "client",
        "server" => "server",
        _ => "both",
    };
    let by = if meta.authors.is_empty() { String::new() } else { format!(" by {}", meta.authors.join(", ")) };
    let terms = if source.url.is_empty() { license.id.clone() } else { format!("{}, {}", license.id, source.url) };
    let credits = if private {
        format!(
            "Private port of {name}{by} ({terms}), started with Hopper: for personal use only, not to be published. Not affiliated with {name}."
        )
    } else {
        format!("Port of {name}{by} ({terms}), started with Hopper. Not affiliated with {name}.")
    };

    // Lang keys of key mappings: `key.<mod>.<action>`, not the categories.
    let named = lang.as_deref().and_then(|l| serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(l).ok());
    let named = named.unwrap_or_default();
    let mut keys: Vec<String> = named
        .keys()
        .filter(|k| k.starts_with("key.") && !k.starts_with("key.categories") && !k.starts_with("key.category"))
        .cloned()
        .collect();
    // Not every mod starts them with `key.`: the converted code reads these too, so they must exist.
    for k in source.converted.iter().flat_map(|(c, _)| &c.keys) {
        if keys.iter().all(|known| key_id(known) != key_id(k)) {
            keys.push(k.clone());
        }
    }

    let entries: BTreeMap<&str, &Entry> = library.entries.iter().map(|e| (e.id.as_str(), e)).collect();
    let mut files = Vec::new();
    let target = source.build.target;
    // Settings are the client's.
    let settings = source.converted.filter(|_| scan.environment != "server").map_or(&[][..], |(c, _)| &c.settings);
    let settings: Vec<String> = settings.iter().map(|s| setting(s, &named)).collect();
    let code = lib_rs(&id, &name, source, &scan, &entries, (&keys, &settings));
    let logs = code.lines().any(|l| !l.trim_start().starts_with("//") && l.contains("log::"));
    files.push(("Cargo.toml".to_string(), cargo_toml(&id, &name, &license.id, target, logs).into_bytes()));
    files.push((
        format!("{}-mod.toml", target.id()),
        (manifest(&id, &name, &meta.description, &license.id, &credits, side, source.build)
            + original.as_ref().map_or("", |(manifest, _)| manifest))
        .into_bytes(),
    ));
    files.push(("src/lib.rs".to_string(), code.into_bytes()));
    let classes = source.converted.map_or(&[][..], |(c, _)| &c.classes.files);
    let draws = source.converted.is_some_and(|(c, _)| c.classes.draws);
    if !classes.is_empty() || draws {
        let mut list: String = classes.iter().map(|(name, _)| format!("pub mod {name};\n")).collect();
        if source.converted.is_some_and(|(c, _)| c.classes.keeps) {
            list += &format!("\n{}", include_str!("convert/classes/kept.txt"));
        }
        if draws {
            let own = match target {
                Target::Horizon => include_str!("convert/classes/graphics_horizon.txt"),
                Target::Sunrise => include_str!("convert/classes/graphics_sunrise.txt"),
            };
            list += &format!("\n{}{own}", include_str!("convert/classes/graphics.txt"));
        }
        files.push(("src/classes/mod.rs".to_string(), list.into_bytes()));
        files.extend(classes.iter().map(|(name, code)| (format!("src/classes/{name}.rs"), code.clone().into_bytes())));
    }
    // A private port copies nothing from the mod: its key names are read from the lang file, but
    // the file itself and the license text stay out.
    let (lang, license_text) = if private { (None, None) } else { (lang, license_text) };
    if let Some(lang) = lang {
        files.push((format!("assets/{id}/lang/en_us.json"), lang));
    }
    let has_license = license_text.is_some();
    if let Some(text) = license_text {
        files.push(("LICENSE".to_string(), text));
    }
    let needs = needed(&scan, &entries, source.converted.map(|(c, _)| c), target);
    files.push((
        "README.md".to_string(),
        readme(
            &name,
            source,
            &license.id,
            &credits,
            &scan,
            has_license,
            original.as_ref().and_then(|(_, text)| text.as_deref()),
            &needs,
            &entries,
        )
        .into_bytes(),
    ));
    files.push(("AGENTS.md".to_string(), agents_md(&id, &name, source, &license.id).into_bytes()));
    files.push(("CLAUDE.md".to_string(), "# Claude Code\n\nRead and follow [AGENTS.md](AGENTS.md).\n\n@AGENTS.md\n".into()));
    files.push((".gitignore".to_string(), format!("/target\n/.{}\n", target.id()).into_bytes()));
    Ok(Project { id, files })
}

/// Notes for an AI coding agent (Codex, Copilot, Cursor, Claude Code) asked to finish the port:
/// what the project is, where to check names, and the rules Hopper itself keeps.
fn agents_md(id: &str, name: &str, source: &Source, license: &str) -> String {
    let target = source.build.target;
    let t = target.id();
    let game = target.name();
    let mut s = String::new();
    let _ = writeln!(s, "# Notes for AI coding agents\n");
    let _ = writeln!(
        s,
        "This project is a port of {original} ({license}) to {game}, started by [Hopper](https://usehopper.dev). Hopper wrote the manifest, the hooks and the TODOs; your job is to fill in the logic. Read `README.md` first: it lists what Hopper couldn't map.\n",
        original = link(name, source.url)
    );
    let _ = writeln!(s, "## Where things are\n");
    let _ = writeln!(s, "- `src/lib.rs`: the `Hooks` impl. Each `TODO` says what the original did in that hook.");
    let _ = writeln!(s, "- `{t}-mod.toml`: the manifest, pinned to the {game} build {}.", source.build.label());
    let _ = writeln!(
        s,
        "- `.{t}/sdk/`: the pinned SDK, fetched the first time the mod tool runs. In `.{t}/sdk/api/crates/{t}-mod-vocab/`: `src/hooks/` has one file per hook, `src/host/` the host functions (`host.x(...)`), and `generated/` the methods on handles such as `PlayerRef` and `MenuRef`."
    );
    let _ = writeln!(
        s,
        "- [usehopper.dev/library](https://usehopper.dev/library): what each Fabric or NeoForge name maps to, with notes on how it differs. The same as JSON, easier to search: <https://usehopper.dev/api/library/full>.\n"
    );
    let _ = writeln!(s, "## Rules\n");
    if source.private {
        let _ = writeln!(
            s,
            "1. **This is a private port.** The original's license ({license}) doesn't let Hopper make a port to publish; the person you work for read it and asked for one for their own use only. **Never publish, upload or share it**, and copy nothing from the original: no code, assets or text. Write the logic yourself from what the TODOs say. **Never decompile the jar.**"
        );
    } else {
        match source.source_code {
            Some(code) => {
                let _ = writeln!(
                    s,
                    "1. **Port from the original's public source code** at {code}, which its {license} license allows. **Never decompile the jar.**"
                );
            }
            None => {
                let why = if source.url.is_empty() { "Hopper had only the mod's jar" } else { "Its Modrinth page links none" };
                let _ = writeln!(
                    s,
                    "1. **Port from the original's public source code**, which its {license} license allows. {why}: ask the person you work for where it is. **Never decompile the jar.**"
                );
            }
        }
    }
    let _ = writeln!(
        s,
        "2. **Only use names that exist in the pinned SDK.** Look a hook or function up in `.{t}/sdk/` before you use it; don't guess. If {game} has no API for something, leave a `// TODO:` saying so instead of faking it. If the mod tool can't fetch the SDK, stop and tell the person you work for: don't pin another build or copy an SDK from somewhere else to get around it."
    );
    if source.private {
        let _ = writeln!(
            s,
            "3. **Keep the credits.** Leave the `credits` line in `{t}-mod.toml` and the private port note in `README.md` as they are."
        );
    } else {
        let _ = writeln!(
            s,
            "3. **Keep the credits.** Leave the original's license (`LICENSE`, when there is one) and the `credits` line in `{t}-mod.toml` as they are, and keep the project's license the same as the original's."
        );
    }
    let _ = writeln!(
        s,
        "4. **Change the manifest only where it says TODO** (your name in `authors`). Keep the pinned build unless the person you work for picks another one."
    );
    let _ = writeln!(s, "5. **It isn't done until it was tested in game.** Say what you couldn't port or test.\n");
    let _ = writeln!(s, "## Checking your work\n");
    if target == Target::Horizon {
        let _ = writeln!(
            s,
            "Run `cargo horizon-mod check`, then `cargo horizon-mod build`, which writes `target/horizon-mod/{id}.hmod`. Fix every error and warning they give. Then the person you work for tests it in game."
        );
    } else {
        let _ = writeln!(
            s,
            "Run `cargo sunrise-mod check` after every edit, then `cargo sunrise-mod build`. Fix every error and warning they give. Sunrise's page for coding agents, <https://playsunrise.net/docs/modding/for-agents>, says how to install the tool and where to look things up. Then the person you work for tests it in game."
        );
    }
    s
}

fn cargo_toml(id: &str, name: &str, license: &str, target: Target, logs: bool) -> String {
    format!(
        r#"[package]
name = "mod-{crate_name}"
version = "0.1.0"
edition = "2024"
license = {license}
publish = false
description = {description}

[dependencies]
# The pinned SDK's API crate, fetched into .{t}/sdk/ by any `cargo {t}-mod` command.
{t}-mod-api = {{ path = ".{t}/sdk/api/crates/{t}-mod-api" }}
{log}"#,
        crate_name = id.replace('_', "-"),
        license = toml_str(license),
        description = toml_str(&format!("{name} for {}, started with Hopper.", target.name())),
        t = target.id(),
        log = if logs { "log = \"0.4\"\n" } else { "" },
    )
}

fn manifest(id: &str, name: &str, description: &str, license: &str, credits: &str, side: &str, build: &Build) -> String {
    format!(
        r#"id = {id}
name = {name}
version = "0.1.0"
description = {description}
# TODO: your name.
authors = []
license = {license}
credits = {credits}
api = "0.2"
side = {side}
capabilities = ["registries"]

# The {target} build this project targets: {label}. Pin the build you test on.
[native]
game = {game}
{key} = {commit}
mixins = {mixins}
"#,
        id = toml_str(id),
        name = toml_str(name),
        description = toml_str(description),
        license = toml_str(license),
        credits = toml_str(credits),
        side = toml_str(side),
        target = build.target.name(),
        key = build.target.id(),
        label = build.label(),
        game = toml_str(&build.game),
        commit = toml_str(&build.commit),
        mixins = toml_str(&build.mixins),
    )
}

/// Library text as it reads for the build's game (see [`Target::words`]).
fn for_target(text: &str, build: &Build) -> String {
    build.target.words(text)
}

/// What the library says of a name the mod uses, on the target: what it becomes, the note, and
/// the status there.
fn said(m: &Mapped, entries: &BTreeMap<&str, &Entry>, build: &Build) -> (String, String, Status) {
    match entries.get(m.entry.as_str()) {
        Some(e) => {
            let on = e.on(build.target);
            (for_target(&on.shown, build), for_target(on.notes, build), on.status)
        }
        None => (for_target(&m.horizon, build), for_target(&m.notes, build), m.status),
    }
}

/// How a mod reads its key mapping `action` on the target: Horizon asks the host; Sunrise gives
/// a reference to the mapping, which counts its own clicks.
fn key_read(build: &Build, action: &str) -> String {
    let horizon = format!("host.consume_click(ID, {})", toml_str(action));
    match build.target {
        Target::Horizon => horizon,
        Target::Sunrise => sunrise_keys(&horizon),
    }
}

/// The parameter names of a hook signature, after `&self`: `fn x(&self, host: &dyn ClientHost, event: &mut E<'_>)`
/// gives `host`, `event`.
fn params(sig: &str) -> Vec<String> {
    let Some(inner) = sig.split_once('(').and_then(|(_, rest)| rest.rsplit_once(')')).map(|(p, _)| p) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in inner.char_indices().chain(std::iter::once((inner.len(), ','))) {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                if let Some((name, _)) = inner[start..i].split_once(':') {
                    names.push(name.trim().to_string());
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    names
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Direct => "direct",
        Status::Partial => "partial",
        Status::Missing => "missing",
    }
}

/// The `use` list for the signatures written: every `CamelCase` type name in them.
fn imports(signatures: &[&str], extra: &[&str]) -> String {
    let mut names: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
    for sig in signatures {
        for word in sig.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            // The rest are the mod API's; these Rust has itself.
            let rust = matches!(word, "Self" | "Option" | "Vec" | "Result" | "String" | "Box");
            if word.starts_with(|c: char| c.is_ascii_uppercase()) && !rust {
                names.push(word.to_string());
            }
        }
    }
    names.sort();
    names.dedup();
    format!("use mod_api::{{self, {}}};", names.join(", "))
}

/// The Rust that registers a setting, under the name the mod's lang file has for it.
fn setting(s: &Setting, named: &serde_json::Map<String, serde_json::Value>) -> String {
    let lang =
        s.lang.iter().find_map(|end| named.keys().find(|k| *k == end || end.starts_with('.') && k.ends_with(end.as_str())));
    let start = format!("{}, {}", toml_str(&s.key), toml_str(lang.unwrap_or(&s.label)));
    let spec = match &s.kind {
        SettingKind::Toggle(default) => format!("toggle({start}, {default})"),
        SettingKind::Range { min, max, step, default } => format!("range({start}, {min:?}, {max:?}, {step:?}, {default:?})"),
        SettingKind::Choice { options, default } => {
            let options = options.iter().map(|o| toml_str(o)).collect::<Vec<_>>().join(", ");
            format!("choice({start}, [{options}], {default})")
        }
    };
    format!("        // `{}` in the original.\n        let _ = r.register_setting(SettingSpec::{spec});", s.java)
}

/// `own`: the lang keys of the mod's key mappings, and the Rust that registers each of its settings.
fn lib_rs(
    id: &str,
    name: &str,
    source: &Source,
    scan: &Scan,
    entries: &BTreeMap<&str, &Entry>,
    own: (&[String], &[String]),
) -> String {
    let (keys, settings) = own;
    let build = source.build;
    // Only the hooks the targeted build has, and for a server-only mod not the client's.
    let all = hook_signatures(build.target);
    let sigs: BTreeMap<&str, &str> = all
        .iter()
        .map(|(h, s)| (*h, *s))
        .filter(|(h, s)| build.has(h) && side_fits(&scan.environment, s))
        .map(|(h, s)| (h, build.was.get(h).map_or(s, String::as_str)))
        .collect();
    // Each hook, with what of the original lands there.
    let mut by_hook: BTreeMap<&str, Vec<&Mapped>> = BTreeMap::new();
    let mut elsewhere: Vec<&Mapped> = Vec::new();
    for m in &scan.mapped {
        match entries.get(m.entry.as_str()).and_then(|e| e.on(build.target).hook) {
            Some(h) if sigs.contains_key(h) && h != "register" => by_hook.entry(h).or_default().push(m),
            _ => elsewhere.push(m),
        }
    }
    let converted = source.converted.map(|(c, _)| c);
    let code = |hook: &str| converted.and_then(|c| c.hooks.get(hook)).map(Vec::as_slice).unwrap_or(&[]);
    // A hook the converter wrote code for also gets its method.
    for hook in converted.iter().flat_map(|c| c.hooks.keys()) {
        if let Some((name, _)) = sigs.get_key_value(hook.as_str()) {
            by_hook.entry(name).or_default();
        }
    }
    let register = sigs.get("register").copied().unwrap_or("fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext)");
    let mut used: Vec<&str> = vec![register];
    used.extend(by_hook.keys().filter_map(|h| sigs.get(h).copied()));
    // The hooks that are methods of a part, by part.
    let mut by_part: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for hook in by_hook.keys() {
        if let Some(part) = build.target.parts().get(hook) {
            by_part.entry(part).or_default().push(hook);
        }
    }
    let mut extra: Vec<&str> = vec!["Hooks"];
    extra.extend(by_part.keys());
    if by_part.contains_key("BlockEntityPart") {
        extra.push("BlockPart");
    }
    if !keys.is_empty() {
        extra.push("KeyRegistration");
    }
    if !settings.is_empty() {
        extra.push("SettingSpec");
    }
    let any_code = |word: &str| by_hook.keys().flat_map(|h| code(h)).flat_map(|b| &b.lines).any(|l| l.contains(word));
    if any_code("Text::") {
        extra.push("Text");
    }
    if any_code("Command::new") {
        extra.push("Command");
    }
    if any_code("CommandArgumentValue::") {
        extra.push("CommandArgumentValue");
    }
    let said = |m: &Mapped| said(m, entries, build);

    let mut s = String::new();
    let page = if source.url.is_empty() { String::new() } else { format!(" ({})", source.url) };
    let _ = writeln!(s, "//! {name} for {}: a port of {}{page}, started with Hopper.", build.target.name(), source.title);
    let _ = writeln!(s, "//!");
    let _ = writeln!(s, "//! Hopper wrote the hooks the original's {} code maps to, with a TODO in each", scan.loader.name());
    let _ = writeln!(s, "//! saying what the original did there. No logic is ported yet: see README.md for");
    let _ = writeln!(s, "//! what has no mapping, and test the mod in game before publishing it.");
    if !elsewhere.is_empty() {
        let _ = writeln!(s, "//!");
        let _ = writeln!(s, "//! Calls the original makes that become host calls or plain Rust:");
        for m in &elsewhere {
            // A hook or host function the target build doesn't have.
            let newer = entries.get(m.entry.as_str()).is_some_and(|e| {
                let on = e.on(build.target);
                on.hook.is_some_and(|h| !build.has(h)) || on.host.is_some_and(|h| calls(h).any(|n| !build.has(&n)))
            });
            let client = entries
                .get(m.entry.as_str())
                .and_then(|e| all.get(e.on(build.target).hook?))
                .is_some_and(|sig| !side_fits(&scan.environment, sig));
            let note = match (newer, build.target) {
                (false, _) if client => ", on the client: a server-only mod can't have it".to_string(),
                (false, _) => String::new(),
                (true, Target::Horizon) => ", needs a newer Horizon build".to_string(),
                (true, t) => format!(", not in {}", t.name()),
            };
            let (shown, _, st) = said(m);
            let _ = writeln!(s, "//! - `{}` -> {shown} ({}{note})", m.fabric, status(st));
        }
    }
    s.push('\n');
    let _ = writeln!(s, "{}", imports(&used, &extra));
    let after_imports = s.len();
    s.push('\n');
    if converted.is_some_and(|c| !c.classes.files.is_empty() || c.classes.draws) {
        s.push_str("/// The original's own classes that need little of the game, for the port's code to use.\n");
        s.push_str("#[allow(unused)]\nmod classes;\n\n");
    }
    let _ = writeln!(s, "pub const ID: &str = {};", toml_str(id));
    let after_id = s.len();
    s.push('\n');
    let ty = pascal(id);
    let _ = writeln!(s, "#[derive(Default)]\nstruct {ty};\n");
    let _ = writeln!(s, "#[mod_api::{}_mod]\nimpl Hooks for {ty} {{", build.target.id());

    // register: the key mappings, and a TODO for settings.
    let config = scan.mapped.iter().any(|m| m.entry.starts_with("config/"));
    let reg = if keys.is_empty() && settings.is_empty() { register.replace("r:", "_r:") } else { register.to_string() }
        .replace("cx:", "_cx:");
    let _ = writeln!(s, "    {reg} {{");
    for k in keys {
        let action = key_id(k);
        let action = action.as_str();
        let default = converted.and_then(|c| c.key_defaults.get(k));
        if default.is_none() {
            let _ = writeln!(
                s,
                "        // TODO: pick a default key (\"key.keyboard.k\"); read it with {}.",
                key_read(build, action)
            );
        }
        let key = default.map_or("key.keyboard.unknown", String::as_str);
        let _ = writeln!(
            s,
            "        r.register_key_mapping(KeyRegistration::new({}, {}).label({}));",
            toml_str(action),
            toml_str(key),
            toml_str(k)
        );
    }
    if !settings.is_empty() {
        let _ =
            writeln!(s, "        // The options of the original's config. One changes nothing until your code reads it, with");
        let _ =
            writeln!(s, "        // host.setting_bool, setting_f64 or setting_choice: take out the ones the port doesn't need.");
    }
    for setting in settings {
        let _ = writeln!(s, "{setting}");
    }
    if config && !settings.is_empty() {
        let _ = writeln!(
            s,
            "        // TODO: the other options of the original's config screen, if there are any (r.register_setting)."
        );
    } else if config {
        let _ = writeln!(s, "        // TODO: one SettingSpec per option of the original's config screen (r.register_setting).");
    }
    for part in by_part.keys() {
        let _ =
            writeln!(s, "        // TODO: attach `{ty}{part}` (below) to {} it is for: r.{}(...).", owner(part), part_call(part));
    }
    if keys.is_empty() && settings.is_empty() && !config && by_part.is_empty() {
        let _ = writeln!(s, "        // Nothing to register: the original has no key mappings or config screen Hopper found.");
    }
    let _ = writeln!(s, "    }}");

    let method = |s: &mut String, hook: &str| {
        let (rows, blocks) = (&by_hook[hook], code(hook));
        let uses = |word: &str| {
            blocks
                .iter()
                .filter(|b| too_new(b, build).is_empty())
                .flat_map(|b| &b.lines)
                .any(|l| !l.trim_start().starts_with("//") && l.contains(word))
        };
        let mut sig = sigs[hook].to_string();
        // What a command does gets a `host` of its own.
        let uses_host = blocks.iter().filter(|b| too_new(b, build).is_empty()).any(|b| {
            let mut inner = None;
            b.lines.iter().any(|l| {
                let (code, pad) = (l.trim_start(), l.len() - l.trim_start().len());
                if inner.is_some_and(|inner| pad > inner) {
                    return false;
                }
                inner = (code.contains("|host, ") && code.ends_with('{')).then_some(pad);
                inner.is_none() && !code.starts_with("//") && (l.contains("host.") || l.contains(", host)"))
            })
        });
        if !uses_host {
            sig = sig.replace("host:", "_host:");
        }
        if !uses("event.") {
            sig = sig.replace("event:", "_event:");
        }
        // Any other parameter (Sunrise's `context: &RegistrationContext`) the code doesn't name.
        for name in params(&sig) {
            let name = name.as_str();
            let named = blocks.iter().filter(|b| too_new(b, build).is_empty()).flat_map(|b| &b.lines).any(|l| {
                !l.trim_start().starts_with("//")
                    && l.match_indices(name).any(|(i, _)| {
                        let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
                        edge(l[..i].chars().next_back()) && edge(l[i + name.len()..].chars().next())
                    })
            });
            if !named && !matches!(name, "host" | "event") && !name.starts_with('_') {
                sig = sig.replacen(&format!("{name}:"), &format!("_{name}:"), 1);
            }
        }
        s.push('\n');
        let _ = writeln!(s, "    {sig} {{");
        for m in rows {
            let via = if m.via == "mixin" { "a mixin on " } else { "" };
            let (_, notes, st) = said(m);
            let _ = writeln!(s, "        // TODO: port {via}`{}` ({}).", m.fabric, status(st));
            if st != Status::Direct {
                let _ = writeln!(s, "        //   {}", comment_line(&notes));
            }
        }
        // What ends a listener, but not the ones after it on the same hook.
        let ends = |l: &str| matches!(l.trim_start(), "return;" | "return Flow::Continue;");
        let mut ends_in_return = false;
        for (i, b) in blocks.iter().enumerate() {
            let newer = too_new(b, build);
            if !newer.is_empty() {
                // Calls this build doesn't have: kept, but as comments.
                let names = newer.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
                let _ = writeln!(
                    s,
                    "        // TODO: converted from {}, but it calls {names}, which {} {} doesn't have.",
                    b.file,
                    build.target.name(),
                    build.label()
                );
                for l in &b.lines {
                    let _ = writeln!(s, "        // {l}");
                }
                continue;
            }
            let _ = match b.lines.iter().all(|l| l.trim_start().starts_with("//")) {
                true => writeln!(s, "        // From {}, which Hopper has no rules for:", b.file),
                false => writeln!(s, "        // Converted from {} by Hopper's rules: check it.", b.file),
            };
            // In a labelled block, so that a `return` in it goes on with the next one.
            let label = i + 1 < blocks.len() && b.lines.iter().any(|l| ends(l));
            if label {
                let _ = writeln!(s, "        'listener{i}: {{");
            }
            for l in &b.lines {
                let _ = match l.trim_start() {
                    code if label && ends(l) => writeln!(s, "            {}break 'listener{i};", &l[..l.len() - code.len()]),
                    _ if label => writeln!(s, "            {l}"),
                    _ => writeln!(s, "        {l}"),
                };
            }
            if label {
                let _ = writeln!(s, "        }}");
            }
            ends_in_return = !label && b.lines.last().is_some_and(|l| l.starts_with("return"));
        }
        if let Some(nothing) = does_nothing(&sig).filter(|_| !ends_in_return) {
            let _ = writeln!(s, "        {nothing}");
        }
        let _ = writeln!(s, "    }}");
    };
    for hook in by_hook.keys().filter(|h| !build.target.parts().contains_key(*h)) {
        method(&mut s, hook);
    }
    let _ = writeln!(s, "}}");
    for (part, hooks) in &by_part {
        let _ = writeln!(s, "\n// TODO: the code of {} the original changes or adds, attached in `register`.", owner(part));
        let _ = writeln!(s, "// Remove `allow(dead_code)` then.\n#[allow(dead_code)]\nstruct {ty}{part};\n");
        if *part == "BlockEntityPart" {
            // A block entity's part is also its block's.
            let _ = writeln!(s, "#[mod_api::{}_part]\nimpl BlockPart for {ty}{part} {{}}\n", build.target.id());
        }
        let _ = write!(s, "#[mod_api::{}_part]\nimpl {part} for {ty}{part} {{", build.target.id());
        hooks.iter().for_each(|hook| method(&mut s, hook));
        let _ = writeln!(s, "}}");
    }
    if let Some(c) = converted {
        let (import, variables) = variables(c, &s);
        s.insert_str(after_id, &variables);
        s.insert_str(after_imports, &import);
    }
    s
}

/// The mod's own variables that the code in `lib` uses: what they import, and their declarations.
fn variables(c: &Converted, lib: &str) -> (String, String) {
    let real = |l: &&str| !l.starts_with("//");
    let lines: BTreeSet<&str> = lib.lines().map(str::trim).filter(real).collect();
    let uses = |l: &str, name: &str, how: &str| {
        let edge = |i: usize| !l[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        l.match_indices(&format!("{name}.{how}")).any(|(i, _)| edge(i))
    };
    let mut out = String::new();
    let mut types = BTreeSet::new();
    for (name, declared) in &c.variables {
        if !lines.iter().any(|l| ["load(", "store(", "fetch_"].iter().any(|how| uses(l, name, how))) {
            continue;
        }
        types.extend(["AtomicBool", "AtomicI32", "AtomicI64"].into_iter().filter(|ty| declared.contains(ty)));
        // Code for a hook that this build doesn't have isn't there, or only as a comment.
        let all = c.hooks.values().flatten().flat_map(|b| &b.lines).map(|l| l.trim()).filter(real);
        let missing = all.filter(|l| uses(l, name, "store(") || uses(l, name, "fetch_")).any(|l| !lines.contains(l));
        if missing {
            let _ =
                writeln!(out, "// TODO: some of the code that changes this isn't here, since this build lacks what it needs.");
        }
        let _ = writeln!(out, "{declared}");
    }
    if types.is_empty() {
        return Default::default();
    }
    let types = types.into_iter().collect::<Vec<_>>().join(", ");
    (format!("use std::sync::atomic::{{{types}, Ordering::Relaxed}};\n"), format!("\n{out}"))
}

/// What a hook returns to leave the game as it is, as the SDK's own default does; none when it returns
/// nothing.
fn does_nothing(sig: &str) -> Option<&'static str> {
    let (_, gives) = sig.rsplit_once(" -> ")?;
    Some(match gives.split('<').next()? {
        "Flow" => "Flow::Continue",
        "bool" => "false",
        "Vec" => "Vec::new()",
        _ => "None",
    })
}

/// What a part is the code of: `BlockPart` → "each block".
fn owner(part: &str) -> &'static str {
    match part {
        "BlockPart" => "each block",
        "BlockEntityPart" => "each block entity type",
        "ItemPart" => "each item",
        "MenuPart" => "each menu type",
        "FluidPart" => "each fluid",
        "MobEffectPart" => "each mob effect",
        _ => "each entity type",
    }
}

/// The `Registrar` function that attaches a part: `BlockEntityPart` → `block_entity_part`.
fn part_call(part: &str) -> String {
    let mut out = String::new();
    for c in part.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn readme(
    name: &str,
    source: &Source,
    license: &str,
    credits: &str,
    scan: &Scan,
    has_license: bool,
    original: Option<&str>,
    needs: &BTreeSet<String>,
    entries: &BTreeMap<&str, &Entry>,
) -> String {
    let build = source.build;
    let target = build.target;
    let mut s = String::new();
    let _ = writeln!(s, "# {name} for {}\n", target.name());
    let _ = writeln!(s, "{credits}\n");
    let _ = writeln!(
        s,
        "> **Not finished.** Hopper made this project from {}'s {} jar: the hooks are in place, but no logic is ported yet. Do the TODOs in `src/lib.rs`, port what is listed below, and test the mod in game before publishing it.\n",
        link(source.title, source.url),
        scan.loader.name()
    );
    if source.private {
        let _ = writeln!(
            s,
            "> **Private port: for your own use only.** {}'s license ({license}) doesn't let Hopper make a port to publish, so don't publish this mod, share it or put it on a mod registry. Nothing from the original was copied in: no code, language file or assets. Read the original's license to be sure it allows even this.\n",
            source.title
        );
    }
    let _ = writeln!(s, "## License\n");
    if source.private {
        let _ = writeln!(s, "The original's license ({license}) applies. This project is only for you.\n");
    } else if has_license {
        let _ = writeln!(
            s,
            "{license}, as the original: see [LICENSE](LICENSE). Keep the original's copyright notice, and say what you changed.\n"
        );
    } else {
        let _ = writeln!(
            s,
            "{license}, as the original. **TODO:** the jar had no license file; add the original's license text as `LICENSE`.\n"
        );
    }
    if source.url.is_empty() {
        let _ = writeln!(
            s,
            "**Hopper couldn't check this license:** it is what the person who made this project said. Make sure it is right before you publish anything.\n"
        );
    }
    let _ = writeln!(s, "## {} build\n", target.name());
    let _ = writeln!(s, "Pinned to the {} build {} in `{}-mod.toml`.", target.name(), build.label(), target.id());
    let oldest = builds::oldest_with(target, needs.iter().map(String::as_str));
    let lacking: Vec<&str> = needs.iter().map(String::as_str).filter(|n| !build.has(n)).collect();
    let names = |l: &[&str]| l.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
    if target == Target::Sunrise {
        let _ = writeln!(
            s,
            "Sunrise is a fork of Horizon with the same kind of mod API: the same hooks and event fields for most of what Hopper maps. Hopper's library notes were checked against Sunrise's mod API, and say the Sunrise way where it differs; [Sunrise's modding book](https://playsunrise.net/docs/) has the details.\n"
        );
        if !lacking.is_empty() {
            let _ = writeln!(
                s,
                "**Sunrise does part of this differently:** it has no {}, which the port would use on Horizon. Hopper kept that code as comments in `src/lib.rs`: port it the Sunrise way.\n",
                names(&lacking)
            );
        }
    } else if lacking.is_empty() {
        let _ = writeln!(s, "Everything this port needs is in Horizon builds from {} on.\n", oldest.label());
    } else {
        let _ = writeln!(
            s,
            "**This build is too old for part of the port:** it doesn't have {} yet, which the port needs. Build {} or newer has everything: pin that one, or work around it.\n",
            names(&lacking),
            oldest.label()
        );
    }
    if let Some(original) = original {
        let _ = writeln!(s, "{original}");
    }
    if let (None, Some(why)) = (source.converted, source.unconverted) {
        let _ = writeln!(s, "## Converted code\n\n{why}\n");
    }
    if let Some((c, from)) = source.converted {
        let _ = writeln!(s, "## Converted code\n");
        if c.statements == 0 {
            let _ = writeln!(s, "Hopper read the source at {from}, but found no event listeners it has rules for.\n");
        } else {
            let _ = writeln!(
                s,
                "Hopper converted {} of the {} Java statements in the listeners it has rules for, from the source at {from}. Each converted block starts with `// Converted from ...: check it.`, and what it couldn't convert is kept as `// TODO (Java):` lines. Converted code may still need fixing before it builds.\n",
                c.converted, c.statements
            );
        }
        if c.kept > 0 {
            let _ = writeln!(
                s,
                "Hopper also put {} of the Java statements in its other listeners and in its mixins in the hooks that these map to, as `// TODO (Java):` lines. Those blocks start with `// From ...`: port them by hand.\n",
                c.kept
            );
        }
        if c.classes.methods > 0 {
            let _ = writeln!(
                s,
                "`src/classes/` has the mod's own classes that need little of the game, in Rust: {} methods with {} Java statements. {} more methods of these classes are listed there as `// TODO (Java):`. Call them from the hooks as `classes::name::Name::method(..)`.\n",
                c.classes.methods, c.classes.statements, c.classes.left
            );
        }
        // Code converted for a hook this build doesn't have has no method to go in: say so.
        let sigs = hook_signatures(target);
        let dropped: Vec<String> =
            c.hooks.keys().filter(|h| !sigs.contains_key(h.as_str()) || !build.has(h)).map(|h| format!("`{h}`")).collect();
        if !dropped.is_empty() {
            let _ = writeln!(
                s,
                "Code Hopper converted for {} isn't in `src/lib.rs`: {} {} has no such hook. Port that part of the original by hand.\n",
                dropped.join(", "),
                target.name(),
                build.label()
            );
        }
        let client: Vec<String> = c
            .hooks
            .keys()
            .filter(|h| sigs.get(h.as_str()).is_some_and(|s| !side_fits(&scan.environment, s)))
            .map(|h| format!("`{h}`"))
            .collect();
        if !client.is_empty() {
            let _ = writeln!(
                s,
                "Code Hopper converted for {} isn't in `src/lib.rs`: it runs on the client, and the original is a server-only mod.\n",
                client.join(", ")
            );
        }
    }
    let missing: Vec<(&Mapped, String)> = scan
        .mapped
        .iter()
        .map(|m| (m, said(m, entries, build)))
        .filter(|(_, (_, _, st))| *st == Status::Missing)
        .map(|(m, (_, notes, _))| (m, notes))
        .collect();
    let _ = writeln!(s, "## Not ported\n");
    if missing.is_empty() && scan.unknown.is_empty() && scan.unknown_mixins.is_empty() {
        let _ = writeln!(s, "Hopper found a mapping for everything the original uses.\n");
    }
    if !missing.is_empty() {
        let _ = writeln!(s, "No {} API yet (as far as Hopper's library knows):\n", target.name());
        for (m, notes) in &missing {
            let _ = writeln!(s, "- `{}`: {}", m.fabric, comment_line(notes));
        }
        s.push('\n');
    }
    if !scan.unknown.is_empty() {
        let _ =
            writeln!(s, "Not in Hopper's library yet (find the {} way by hand, and consider adding a mapping):\n", target.name());
        for u in &scan.unknown {
            if u.members.is_empty() {
                let _ = writeln!(s, "- `{}`", u.class);
            } else {
                let _ = writeln!(s, "- `{}`: {}", u.class, u.members.join(", "));
            }
        }
        s.push('\n');
    }
    if !scan.unknown_mixins.is_empty() {
        let _ = writeln!(s, "Mixin targets not in the library yet:\n");
        for m in &scan.unknown_mixins {
            let _ = writeln!(s, "- `{m}`");
        }
        s.push('\n');
    }
    if !scan.compat_mixins.is_empty() {
        let _ = writeln!(s, "Mixins into other mods, for when those are installed too (port them only if that mod is ported):\n");
        for m in &scan.compat_mixins {
            let _ = writeln!(s, "- `{m}`");
        }
        s.push('\n');
    }
    let other: Vec<String> = scan.requires.iter().filter(|r| !r.known).map(|r| format!("`{}`", r.id)).collect();
    if !other.is_empty() {
        let _ = writeln!(
            s,
            "Other mods this one requires: {}. Hopper doesn't read what it uses of them, so check that yourself: the port needs something in their place.\n",
            other.join(", ")
        );
    }
    if !scan.optional_code.is_empty() {
        let _ = writeln!(s, "Optional support for other mods, for when those are installed too. The port works without it:\n");
        for o in &scan.optional_code {
            let _ = writeln!(s, "- `{}`: {}", o.package, o.classes.join(", "));
        }
        s.push('\n');
    }
    if !scan.other_code.is_empty() {
        let _ = writeln!(
            s,
            "Code this mod uses that Hopper didn't read, from another mod or a jar inside this one. Check what the port needs in its place:\n"
        );
        for o in &scan.other_code {
            let _ = writeln!(s, "- `{}`: {}", o.package, o.classes.join(", "));
        }
        s.push('\n');
    }
    if !scan.bundled_read.is_empty() {
        let _ = writeln!(s, "Bundled jars read as part of the mod: {}\n", scan.bundled_read.join(", "));
    }
    let unread = scan.bundled_unread();
    if !unread.is_empty() {
        let _ = writeln!(s, "Bundled jars Hopper didn't check: {}\n", unread.join(", "));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_names() {
        assert_eq!(horizon_id("command-keys"), "command_keys");
        assert_eq!(horizon_id("MyMod"), "mymod");
        assert_eq!(horizon_id("--"), "ported_mod");
        assert_eq!(pascal("command_keys"), "CommandKeys");
        assert_eq!(pascal("3d_skin"), "Mod3dSkin");
    }

    #[test]
    fn hook_data_is_there() {
        for t in Target::ALL {
            let sigs = hook_signatures(t);
            assert!(sigs["client_tick_post"].starts_with("fn client_tick_post(&self"), "{}", t.name());
            assert!(sigs.contains_key("register"), "{}", t.name());
            assert_eq!(builds::newest(t).game, if t == Target::Horizon { "26.4.1" } else { "26.3" });
        }
    }

    fn jar() -> Vec<u8> {
        jar_named("Keys")
    }

    /// A jar with only a `fabric.mod.json`: enough for the generator.
    fn jar_named(name: &str) -> Vec<u8> {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("fabric.mod.json", o).unwrap();
        write!(z, r#"{{"id":"keys","name":"{name}","environment":"client"}}"#).unwrap();
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn a_jars_name_adds_no_code_to_the_project() {
        let source = Source {
            title: "Keys",
            url: "https://modrinth.com/mod/keys",
            license: "MIT",
            converted: None,
            unconverted: None,
            source_code: None,
            build: builds::newest(Target::Horizon),
            sha512: None,
            private: false,
        };
        let code = |name: &str| {
            let p = generate(&Library::default(), &source, &jar_named(name)).unwrap();
            let lib = String::from_utf8(p.files.into_iter().find(|(n, _)| n == "src/lib.rs").unwrap().1).unwrap();
            lib.lines().filter(|l| !l.trim_start().starts_with("//")).map(str::to_string).collect::<Vec<_>>()
        };
        assert_eq!(code("Keys"), code(r"Keys\npub const FROM_THE_NAME: u8 = 1; //"));
    }

    #[test]
    fn writes_notes_for_coding_agents() {
        for (target, code) in [(Target::Horizon, Some("https://github.com/a/keys")), (Target::Sunrise, None)] {
            let source = Source {
                title: "Keys",
                url: "https://modrinth.com/mod/keys",
                license: "MIT",
                converted: None,
                unconverted: None,
                source_code: code,
                build: builds::newest(target),
                sha512: None,
                private: false,
            };
            let p = generate(&Library::default(), &source, &jar()).unwrap();
            let file = |name: &str| p.files.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8_lossy(b).into_owned());
            let agents = file("AGENTS.md").unwrap();
            assert!(
                agents.contains("[Keys](https://modrinth.com/mod/keys) (MIT)") && agents.contains("Never decompile"),
                "{agents}"
            );
            assert!(agents.contains(&format!(".{}/sdk/api/crates/{}-mod-vocab/`", target.id(), target.id())), "{agents}");
            assert!(agents.contains("`src/host/`") && agents.contains("api/library/full"), "{agents}");
            assert!(agents.contains("can't fetch the SDK, stop"), "{agents}");
            match target {
                Target::Horizon => {
                    assert!(agents.contains("at https://github.com/a/keys"), "{agents}");
                    assert!(
                        agents.contains("`cargo horizon-mod check`") && agents.contains("target/horizon-mod/keys.hmod"),
                        "{agents}"
                    );
                }
                Target::Sunrise => {
                    assert!(agents.contains("links none") && agents.contains("modding/for-agents"), "{agents}");
                    assert!(agents.contains("`cargo sunrise-mod check`"), "{agents}");
                }
            }
            assert!(file("CLAUDE.md").unwrap().contains("@AGENTS.md"));
        }
    }

    #[test]
    fn sunrise_keys_read_through_the_mapping() {
        assert_eq!(
            sunrise_keys("while host.consume_click(ID, \"open\") && !host.is_down(ID, \"b\") {"),
            "while host.mod_key_mapping(ID, \"open\").and_then(|k| k.consume_click(host)).unwrap_or(false) \
             && !host.mod_key_mapping(ID, \"b\").and_then(|k| k.is_down(host)).unwrap_or(false) {"
        );
        assert_eq!(sunrise_keys("host.chat_line(x);"), "host.chat_line(x);");
    }

    fn block(lines: &[&str]) -> Vec<Block> {
        vec![Block { file: "Keys.java".into(), lines: lines.iter().map(|l| l.to_string()).collect() }]
    }

    fn files(c: &Converted, target: Target) -> (String, String) {
        let source = Source {
            title: "Keys",
            url: "https://modrinth.com/mod/keys",
            license: "MIT",
            converted: Some((c, "https://github.com/a/keys")),
            unconverted: None,
            source_code: None,
            build: builds::newest(target),
            sha512: None,
            private: false,
        };
        let p = generate(&Library::default(), &source, &jar()).unwrap();
        let file = |name: &str| p.files.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8_lossy(b).into_owned());
        (file("src/lib.rs").unwrap(), file("README.md").unwrap())
    }

    #[test]
    fn keys_the_source_makes_are_registered() {
        let mut c = Converted::default();
        c.keys.insert("com.demo.keys.toggleMod".into());
        c.keys.insert("key.keys.open".into());
        c.key_defaults.insert("com.demo.keys.toggleMod".into(), "key.keyboard.k".into());
        c.hooks.insert("client_tick_post".into(), block(&["while host.consume_click(ID, \"demo_keys_togglemod\") {", "}"]));
        let (lib, _) = files(&c, Target::Horizon);
        let new = "KeyRegistration::new(\"demo_keys_togglemod\", \"key.keyboard.k\").label(\"com.demo.keys.toggleMod\")";
        assert!(lib.contains(new), "{lib}");
        assert_eq!(lib.matches("KeyRegistration::new(\"open\"").count(), 1, "one of each key: {lib}");
    }

    #[test]
    fn sunrise_projects_get_the_sunrise_way() {
        let mut c = Converted::default();
        c.hooks.insert("client_tick_post".into(), block(&["while host.consume_click(ID, \"open\") {", "}"]));
        c.hooks.insert("register_client_commands".into(), block(&["event.commands.push(Command::new(\"hi\"));"]));
        c.hooks.insert("command".into(), block(&["if event.command == \"hi\" {", "    return Flow::Cancel;", "}"]));
        c.sunrise.insert(
            "register_client_commands".into(),
            block(&["event.commands.push(Command::new(\"hi\").executes_client(|_host, _invocation| {", "    Some(1)", "}));"]),
        );
        c.sunrise.insert("command".into(), vec![]);
        let (lib, readme) = files(&c, Target::Sunrise);
        assert!(
            lib.contains(
                "        while host.mod_key_mapping(ID, \"open\").and_then(|k| k.consume_click(host)).unwrap_or(false) {"
            ),
            "{lib}"
        );
        assert!(lib.contains("        event.commands.push(Command::new(\"hi\").executes_client(|_host, _invocation| {"), "{lib}");
        assert!(lib.contains("use mod_api::{self, ClientHost, ClientTickPostEvent, Command, Hooks,"), "{lib}");
        assert!(!lib.contains("fn command(") && !lib.contains("which Sunrise"), "nothing kept as comments: {lib}");
        assert!(!readme.contains("isn't in `src/lib.rs`") && !readme.contains("differently"), "{readme}");
        // Horizon keeps its own way.
        let (lib, _) = files(&c, Target::Horizon);
        assert!(lib.contains("        while host.consume_click(ID, \"open\") {") && lib.contains("fn command("), "{lib}");
        assert!(!lib.contains("executes_client"), "{lib}");
    }

    /// A jar whose one class calls `class.member()`.
    fn calling(class: &str, member: &str) -> Vec<u8> {
        use std::io::Write;
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 9];
        c.extend(utf8("keys/Main"));
        c.extend([7, 0, 1]);
        c.extend(utf8(class));
        c.extend([7, 0, 3]);
        c.extend(utf8(member));
        c.extend(utf8("()V"));
        c.extend([12, 0, 5, 0, 6, 10, 0, 4, 0, 7]);
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("fabric.mod.json", o).unwrap();
        z.write_all(br#"{"id":"keys","name":"Keys","environment":"*"}"#).unwrap();
        z.start_file("keys/Main.class", o).unwrap();
        z.write_all(&c).unwrap();
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn an_older_build_is_warned_about_handle_methods_it_lacks() {
        let library = crate::library::whole();
        // The newest build before `LevelRef::is_village` and `PlayerRef::award_advancement`.
        let old = builds::find(Target::Horizon, "7ec3f5b").unwrap();
        let warned = |build: &'static Build, class: &str, member: &str, shown: &str| {
            let source = Source {
                title: "Keys",
                url: "https://modrinth.com/mod/keys",
                license: "MIT",
                converted: None,
                unconverted: None,
                source_code: None,
                build,
                sha512: None,
                private: false,
            };
            let p = generate(library, &source, &calling(class, member)).unwrap();
            let lib = String::from_utf8(p.files.into_iter().find(|(n, _)| n == "src/lib.rs").unwrap().1).unwrap();
            let line = lib.lines().find(|l| l.contains(shown)).unwrap_or_else(|| panic!("no {shown} in {lib}"));
            line.contains("needs a newer Horizon build")
        };
        for (class, member, shown) in [
            ("net/minecraft/server/level/ServerLevel", "isVillage", "LevelRef::is_village"),
            ("net/minecraft/server/PlayerAdvancements", "award", "PlayerRef::award_advancement"),
            // Its name is also a hook's, which 7ec3f5b has.
            ("net/minecraft/server/PlayerAdvancements", "getOrStartProgress", "PlayerRef::advancement_progress"),
        ] {
            assert!(warned(old, class, member, shown), "{shown}");
            assert!(!warned(builds::newest(Target::Horizon), class, member, shown), "{shown}");
        }
        // Written on the type itself, and in every build.
        assert!(!warned(old, "net/minecraft/world/level/Level", "getCapability", "LevelRef::capability"));
        for build in builds::all(Target::Horizon) {
            assert!(calls("LevelRef::capability").all(|n| build.has(&n)), "{}", build.label());
        }
    }

    #[test]
    fn handle_methods_are_named_as_a_builds_lacks_list_names_them() {
        let names = |line: &str| calls(line).collect::<Vec<_>>();
        assert_eq!(names("LevelRef::is_village"), ["level_is_village", "LevelRef::is_village"]);
        assert_eq!(names("ModKeyMappingRef::set_binding")[0], "mod_key_mapping_set_binding");
        assert_eq!(names("DimensionKey::open, host.log")[..2], ["log", "dimension_key_open"]);
        assert_eq!(names("LevelTicksHost::schedule_block_tick"), Vec::<String>::new());
    }

    #[test]
    fn a_return_in_one_listener_leaves_the_next() {
        let guard = ["if host.playing() {", "    return;", "}"];
        let ticks = [block(&guard), block(&["host.is_down(ID, \"a\");"])].concat();
        let cancels = ["if event.overlay {", "    return Flow::Cancel;", "}", "return Flow::Continue;"];
        let chats = [block(&cancels), block(&cancels)].concat();
        let c = Converted {
            hooks: [("client_tick_post".to_string(), ticks), ("client_chat_received".to_string(), chats)].into(),
            ..Converted::default()
        };
        let (lib, _) = files(&c, Target::Horizon);
        let lib: Vec<&str> = lib.lines().map(str::trim_start).collect();
        let after =
            |start: &str| lib[lib.iter().position(|l| *l == start).unwrap_or_else(|| panic!("{start}: {lib:?}"))..].to_vec();
        assert_eq!(after("'listener0: {")[1..5], ["if event.overlay {", "return Flow::Cancel;", "}", "break 'listener0;"]);
        // Nothing comes after the last one.
        assert_eq!(
            after("break 'listener0;")[1..7],
            [
                "}",
                "// Converted from Keys.java by Hopper's rules: check it.",
                "if event.overlay {",
                "return Flow::Cancel;",
                "}",
                "return Flow::Continue;"
            ]
        );
        assert_eq!(after("if host.playing() {")[1..4], ["break 'listener0;", "}", "}"]);
        assert!(!lib.contains(&"'listener1: {"));
    }

    #[test]
    fn options_become_settings() {
        let setting = |key: &str, lang: &str, kind| Setting {
            key: key.into(),
            label: "A \"label\"".into(),
            lang: vec![lang.into()],
            kind,
            java: format!("Config.{key}"),
        };
        let c = Converted {
            settings: vec![
                setting("hide", ".option.hide", SettingKind::Toggle(true)),
                setting("size", "key.keys.open", SettingKind::Range { min: 0.0, max: 2.5, step: 0.1, default: 1.0 }),
                setting("side", "side", SettingKind::Choice { options: vec!["Left".into(), "Right".into()], default: 1 }),
            ],
            ..Converted::default()
        };
        for target in [Target::Horizon, Target::Sunrise] {
            let (lib, _) = files(&c, target);
            for line in [
                "// `Config.hide` in the original.\n        let _ = r.register_setting(SettingSpec::toggle(\"hide\", \"A \\\"label\\\"\", true));",
                "r.register_setting(SettingSpec::range(\"size\", \"A \\\"label\\\"\", 0.0, 2.5, 0.1, 1.0));",
                "r.register_setting(SettingSpec::choice(\"side\", \"A \\\"label\\\"\", [\"Left\", \"Right\"], 1));",
            ] {
                assert!(lib.contains(line), "{line}\n{lib}");
            }
            assert!(lib.contains("SettingSpec, ") || lib.contains(", SettingSpec}"), "{lib}");
        }
        let named = serde_json::from_str(r#"{"text.autoconfig.keys.option.hide":"Hide it"}"#).unwrap();
        assert!(super::setting(&c.settings[0], &named).contains("toggle(\"hide\", \"text.autoconfig.keys.option.hide\", true)"));
    }

    #[test]
    fn the_mods_own_classes_have_their_files() {
        let written = vec![("side".to_string(), "pub struct Side {}\n".to_string())];
        let c = Converted {
            classes: Classes { files: written, keeps: true, draws: false, statements: 4, methods: 2, left: 1 },
            ..Converted::default()
        };
        let (lib, readme) = files(&c, Target::Horizon);
        assert!(lib.contains("#[allow(unused)]\nmod classes;\n"), "{lib}");
        assert!(readme.contains("2 methods with 4 Java statements. 1 more"), "{readme}");
        assert!(!files(&Converted::default(), Target::Horizon).0.contains("mod classes"));
    }

    #[test]
    fn sunrise_cannot_open_the_settings_page() {
        let hooks = BTreeMap::from([("client_tick_post".into(), block(&["host.open_mod_settings(ID);"]))]);
        let c = Converted { hooks, statements: 1, converted: 1, ..Converted::default() };
        assert!(files(&c, Target::Horizon).0.contains("host.open_mod_settings(ID);"));
        let (lib, _) = files(&c, Target::Sunrise);
        assert!(!lib.contains("host.open_mod_settings") && lib.contains("// TODO: open the mod's settings page."), "{lib}");
    }

    #[test]
    fn code_without_rules_says_so() {
        let kept = Block { file: "Keys.java".into(), lines: vec!["// TODO (Java): load(server);".into()] };
        let converted = block(&["let _ = host.is_paused();", "// TODO (Java): load(client);"]);
        let c = Converted {
            hooks: BTreeMap::from([("client_tick_post".into(), converted), ("server_started".into(), vec![kept])]),
            statements: 2,
            converted: 1,
            kept: 1,
            ..Converted::default()
        };
        let (lib, readme) = files(&c, Target::Horizon);
        assert!(readme.contains("converted 1 of the 2 Java statements in the listeners it has rules for"), "{readme}");
        assert!(readme.contains("1 of the Java statements in its other listeners and in its mixins"), "{readme}");
        assert!(
            lib.contains("        // From Keys.java, which Hopper has no rules for:\n        // TODO (Java): load(server);\n"),
            "{lib}"
        );
        assert_eq!(lib.matches("// Converted from").count(), 1, "{lib}");
    }

    #[test]
    fn sunrise_projects_keep_what_sunrise_lacks_as_comments() {
        let mut c = Converted::default();
        c.hooks.insert("client_tick_post".into(), block(&["while host.mod_key(ID, \"open\").is_some() {", "}"]));
        c.hooks.insert("register_client_commands".into(), block(&["event.commands.push(Command::new(\"hi\"));"]));
        c.hooks.insert("command".into(), block(&["return Flow::Cancel;"]));
        for target in Target::ALL {
            let source = Source {
                title: "Keys",
                url: "https://modrinth.com/mod/keys",
                license: "MIT",
                converted: Some((&c, "https://github.com/a/keys")),
                unconverted: None,
                source_code: None,
                build: builds::newest(target),
                sha512: None,
                private: false,
            };
            let p = generate(&Library::default(), &source, &jar()).unwrap();
            let file = |name: &str| p.files.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8_lossy(b).into_owned());
            let (lib, readme) = (file("src/lib.rs").unwrap(), file("README.md").unwrap());
            match target {
                Target::Horizon => {
                    assert!(file("horizon-mod.toml").is_some() && file("sunrise-mod.toml").is_none());
                    assert!(lib.contains("#[mod_api::horizon_mod]"), "{lib}");
                    assert!(lib.contains("        while host.mod_key(ID, \"open\").is_some() {"), "{lib}");
                    assert!(lib.contains("fn command("), "{lib}");
                }
                Target::Sunrise => {
                    let manifest = file("sunrise-mod.toml").unwrap();
                    assert!(manifest.contains("\nsunrise = \"") && !manifest.contains("horizon ="), "{manifest}");
                    assert!(
                        file("Cargo.toml")
                            .unwrap()
                            .contains("sunrise-mod-api = { path = \".sunrise/sdk/api/crates/sunrise-mod-api\" }")
                    );
                    assert_eq!(file(".gitignore").unwrap(), "/target\n/.sunrise\n");
                    assert!(lib.contains("#[mod_api::sunrise_mod]"), "{lib}");
                    // What Sunrise doesn't have stays, as comments that say why.
                    assert!(lib.contains("which Sunrise") && lib.contains("        // while host.mod_key("), "{lib}");
                    assert!(lib.contains("        // event.commands.push(Command::new"), "{lib}");
                    assert!(!lib.contains("fn command("), "{lib}");
                    assert!(readme.contains("Code Hopper converted for `command` isn't in `src/lib.rs`"), "{readme}");
                    assert!(readme.contains("# Keys for Sunrise") && readme.contains("## Sunrise build"), "{readme}");
                }
            }
        }
    }

    #[test]
    fn a_method_of_a_part_gets_an_impl_of_its_own() {
        let mut c = Converted::default();
        for hook in ["client_tick_post", "use_item_on", "use_on", "block_entity_tick"] {
            c.hooks.insert(hook.into(), vec![]);
        }
        for target in Target::ALL {
            let (lib, _) = files(&c, target);
            let id = target.id();
            // The trait each method is written in, in the order of the file.
            let mut within = "";
            let methods: Vec<(&str, &str)> = lib
                .lines()
                .filter_map(|l| {
                    within = l.strip_prefix("impl ").and_then(|l| l.split(' ').next()).unwrap_or(within);
                    Some((within, l.strip_prefix("    fn ")?.split('(').next()?))
                })
                .collect();
            let expected = [
                ("Hooks", "register"),
                ("Hooks", "client_tick_post"),
                ("BlockEntityPart", "block_entity_tick"),
                ("BlockPart", "use_item_on"),
                ("ItemPart", "use_on"),
            ];
            assert_eq!(methods, expected, "{lib}");
            // The SDK wants a block's part of a block entity's too.
            assert!(lib.contains(&format!("#[mod_api::{id}_part]\nimpl BlockPart for KeysBlockEntityPart {{}}")), "{lib}");
            assert!(lib.contains("attach `KeysBlockPart` (below) to each block it is for: r.block_part(...)"), "{lib}");
            // They return an answer, unlike most hooks: none, so the game does what it did.
            assert!(lib.contains(") -> Option<InteractionResult> {\n        None\n    }"), "{lib}");
            assert!(!lib.contains("Option, ") && !lib.contains("mod_api ::"), "{lib}");
        }
    }

    #[test]
    fn an_older_build_gets_the_signature_it_had() {
        let mut c = Converted::default();
        c.hooks.insert("living_breathe".into(), vec![]);
        let lib = |build: &'static Build| {
            let source = Source {
                title: "Keys",
                url: "https://modrinth.com/mod/keys",
                license: "MIT",
                converted: Some((&c, "https://github.com/a/keys")),
                unconverted: None,
                source_code: None,
                build,
                sha512: None,
                private: false,
            };
            let p = generate(&Library::default(), &source, &jar()).unwrap();
            String::from_utf8(p.files.into_iter().find(|(n, _)| n == "src/lib.rs").unwrap().1).unwrap()
        };
        assert!(lib(builds::newest(Target::Horizon)).contains("fn living_breathe(&self, _host: &mut dyn ServerHost,"));
        let old = lib(builds::find(Target::Horizon, "7ec3f5b").unwrap());
        assert!(old.contains("fn living_breathe(&self, _host: &dyn LoopContext,") && !old.contains("ServerHost"), "{old}");
    }

    #[test]
    fn a_server_only_mod_gets_no_client_hooks() {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        z.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(br#"{"id":"keys","name":"Keys","environment":"server"}"#).unwrap();
        let jar = z.finish().unwrap().into_inner();
        let mut c = Converted::default();
        for hook in ["command", "player_logged_in"] {
            c.hooks.insert(hook.into(), block(&["let _ = 1;"]));
        }
        let source = Source {
            title: "Keys",
            url: "https://modrinth.com/mod/keys",
            license: "MIT",
            converted: Some((&c, "https://github.com/a/keys")),
            unconverted: None,
            source_code: None,
            build: builds::newest(Target::Horizon),
            sha512: None,
            private: false,
        };
        let p = generate(&Library::default(), &source, &jar).unwrap();
        let file = |name: &str| String::from_utf8_lossy(&p.files.iter().find(|(n, _)| n == name).unwrap().1).into_owned();
        assert!(file("horizon-mod.toml").contains("side = \"server\""));
        let lib = file("src/lib.rs");
        assert!(lib.contains("fn player_logged_in(") && !lib.contains("fn command(") && !lib.contains("ClientHost"), "{lib}");
        assert!(file("README.md").contains("Code Hopper converted for `command` isn't in"));
    }

    #[test]
    fn hook_parameters() {
        assert_eq!(params("fn x(&self, host: &dyn ClientHost, event: &mut E<'_, A>) -> Flow"), ["host", "event"]);
        assert_eq!(
            params("fn register_gui_layers(&self, context: &RegistrationContext, event: &mut R<'_>)"),
            ["context", "event"]
        );
        assert!(params("fn client_setup(&self)").is_empty());
    }

    #[test]
    fn library_text_names_the_target() {
        let text = "Horizon saves it; Hooks (#[mod_api::horizon_mod]).";
        assert_eq!(for_target(text, builds::newest(Target::Horizon)), text);
        assert_eq!(for_target(text, builds::newest(Target::Sunrise)), "Sunrise saves it; Hooks (#[mod_api::sunrise_mod]).");
    }

    #[test]
    fn lang_files_lose_their_comments() {
        let plain = |s: &str| String::from_utf8(plain_lang(s.as_bytes().to_vec())).unwrap();
        assert_eq!(
            plain("{\n  // By me\n  \"key.a.b\": \"see https://a.b # \\\" // c\", /* x\n */ \"c\": \"d\" # e\n}"),
            "{\n  \n  \"key.a.b\": \"see https://a.b # \\\" // c\",  \"c\": \"d\" \n}"
        );
        for same in ["{\"a\": \"/* b */\"}", "{ // broken\n \"a\" }", "{\"a"] {
            assert_eq!(plain(same), same);
        }
    }

    #[test]
    fn toml_strings_escape() {
        assert_eq!(toml_str("a \"b\" \\"), "\"a \\\"b\\\" \\\\\"");
    }
}
