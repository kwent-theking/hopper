//! What Modrinth's answers say about a project and its versions, and which file Hopper checks:
//! everything about checking a mod from Modrinth except the network, so a browser can do the
//! fetching (see `web/`) and the server (`modrinth.rs`) can share the same rules.

use crate::Report;
use crate::library::Library;
use crate::limits::Limits;
use crate::meta::{Loader, Parts};
use serde::Serialize;
use std::collections::BTreeSet;
use std::io::{Read, Seek};
use zip::ZipArchive;

const API: &str = "https://api.modrinth.com/v2";

/// What was checked, and the report.
#[derive(Debug, Serialize)]
pub struct Checked {
    pub slug: String,
    pub title: String,
    pub icon_url: Option<String>,
    /// The version and file checked; missing when the license stopped the check.
    pub version: Option<String>,
    pub file: Option<String>,
    /// The Minecraft versions Modrinth lists for that file, a jar from this computer included; none
    /// when Modrinth doesn't have it, or the license stopped the check.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<String>,
    pub report: Report,
}

/// `https://modrinth.com/mod/sodium/versions` or `sodium`: the project's slug or id. None when
/// it isn't one (only letters, digits, `-`, `_` and `.` can be).
pub fn slug(target: &str) -> Option<&str> {
    let t = target.trim().trim_end_matches('/');
    let s = match t.split_once("modrinth.com/") {
        Some((_, rest)) => rest.split('/').nth(1)?,
        None => t,
    };
    let s = s.split(['?', '#']).next()?;
    let ok = !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    ok.then_some(s)
}

/// A Minecraft version as Modrinth names them (`26.3`, `26.3-rc-2`).
pub fn game_ok(g: &str) -> bool {
    !g.is_empty() && g.len() <= 32 && g.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// A Modrinth project, as far as Hopper needs it.
#[derive(Clone, Debug)]
pub struct Project {
    /// Empty for a mod that isn't on Modrinth, from a jar on this computer.
    pub slug: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub license: String,
    pub source_url: Option<String>,
}

/// The Fabric or NeoForge file of one version of a project.
#[derive(Clone, Debug)]
pub struct Version {
    /// Modrinth's id of the version: letters and digits, the same for as long as it exists.
    pub id: String,
    pub number: String,
    pub file_name: String,
    pub file_url: String,
    pub size: u64,
    /// The file's SHA-512, as Modrinth gives it.
    pub sha512: Option<String>,
    /// The Minecraft versions it is for.
    pub games: Vec<String>,
}

/// What the network says before anything is downloaded.
#[derive(Debug)]
pub enum Resolved {
    /// The license stops the check: the report says why, and nothing is downloaded.
    Stopped(Box<Checked>, Project),
    /// The license allows porting: the version to check.
    Ready(Project, Version),
}

/// The version to check, from Modrinth's list of Fabric and NeoForge versions (newest first):
/// the newest Fabric one for the newest Minecraft version the mod has a file for, else the
/// newest file for it. Fabric first, because the library knows the most about Fabric; but not
/// an old Fabric file over a current NeoForge one. The newest Minecraft version, not the newest
/// upload: a backport for 1.21.1 published after the 26.3 file is not the one to check.
pub(crate) fn pick(versions: &[serde_json::Value]) -> Option<&serde_json::Value> {
    let newest = for_newest_game(versions)?;
    fabric_beside(versions, newest).or(Some(newest))
}

/// Whether [`pick`] chooses the same from `versions`, the newest uploads of a project (newest first), as from all of
/// them, so that the older ones needn't be asked for. `p` is the project's own answer, which has the Minecraft versions
/// and the loaders of all of them together.
pub fn settled(p: &serde_json::Value, versions: &[serde_json::Value]) -> bool {
    for_newest_game(versions).is_some_and(|newest| {
        newest_release(newest) >= newest_release(p) && (fabric_beside(versions, newest).is_some() || !has_loader(p, "fabric"))
    })
}

/// The versions of a project out of a bulk answer, which has them in any order and for every loader, as the answer of
/// [`versions_url`] has them: the Fabric and NeoForge ones, newest first.
pub fn as_listed(versions: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let mut out: Vec<_> = versions.into_iter().filter(|v| has_loader(v, "fabric") || has_loader(v, "neoforge")).collect();
    // All in UTC. Without the `Z`, since `…:42Z` would come after `…:42.5Z`.
    let published = |v: &serde_json::Value| v["date_published"].as_str().unwrap_or_default().trim_end_matches('Z').to_string();
    out.sort_by_cached_key(|v| std::cmp::Reverse(published(v)));
    out
}

fn has_loader(v: &serde_json::Value, loader: &str) -> bool {
    v["loaders"].as_array().is_some_and(|l| l.iter().any(|x| x == loader))
}

/// The newest Minecraft release `v` is for, as its numbers (`26.1.2` → [26, 1, 2]); snapshots and other names don't count.
fn newest_release(v: &serde_json::Value) -> Vec<u32> {
    let release = |g: &serde_json::Value| g.as_str()?.split('.').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<_>>>();
    v["game_versions"].as_array().into_iter().flatten().filter_map(release).max().unwrap_or_default()
}

/// The first (newest uploaded) of the versions for the newest Minecraft.
fn for_newest_game(versions: &[serde_json::Value]) -> Option<&serde_json::Value> {
    versions.iter().fold(None::<&serde_json::Value>, |top, v| match top {
        Some(t) if newest_release(t) >= newest_release(v) => Some(t),
        _ => Some(v),
    })
}

/// The first Fabric version for one of the Minecraft versions `newest` is for.
fn fabric_beside<'v>(versions: &'v [serde_json::Value], newest: &serde_json::Value) -> Option<&'v serde_json::Value> {
    let games = |v: &serde_json::Value| v["game_versions"].as_array().cloned().unwrap_or_default();
    let newest_games = games(newest);
    versions.iter().find(|v| has_loader(v, "fabric") && games(v).iter().any(|g| newest_games.contains(g)))
}

/// Why a project has no version Hopper can read: `loaders` are the ones the project has across
/// all its versions, so a Fabric mod for older Minecraft versions isn't called Forge-only.
pub(crate) fn no_version(title: &str, game: Option<&str>, loaders: &[&str]) -> String {
    let readable = loaders.iter().any(|l| matches!(*l, "fabric" | "neoforge"));
    let why = if readable {
        match game {
            Some(_) => " (its Fabric and NeoForge versions are for other Minecraft versions)",
            None => "",
        }
    } else if loaders.contains(&"forge") {
        " (it has Forge versions only: Hopper reads Fabric and NeoForge mods)"
    } else {
        ""
    };
    match game {
        Some(g) => format!("{title} has no Fabric or NeoForge version for {g} on Modrinth{why}"),
        None => format!("{title} has no Fabric or NeoForge version on Modrinth{why}"),
    }
}

/// The project page's address on Modrinth's API.
pub fn project_url(slug: &str) -> String {
    format!("{API}/project/{slug}")
}

/// The address of the version that has the file with this SHA-512.
pub fn file_url(sha512: &str) -> String {
    format!("{API}/version_file/{sha512}?algorithm=sha512")
}

/// The address of `project`'s Fabric and NeoForge versions, for Minecraft `game` when given.
/// Without the changelogs: Hopper doesn't use them, and with them a mod with many versions is
/// tens of megabytes.
pub fn versions_url(project: &Project, game: Option<&str>) -> String {
    let mut url =
        format!("{API}/project/{}/version?loaders=%5B%22fabric%22,%22neoforge%22%5D&include_changelog=false", project.slug);
    if let Some(g) = game {
        url += &format!("&game_versions=%5B%22{g}%22%5D");
    }
    url
}

/// The project from Modrinth's answer for `slug`.
pub fn read_project(p: &serde_json::Value, slug: &str) -> Result<Project, String> {
    if p["project_type"].as_str() != Some("mod") {
        return Err(format!("{slug} is a {}, not a mod", p["project_type"].as_str().unwrap_or("project")));
    }
    let slug = p["slug"].as_str().unwrap_or(slug).to_string();
    Ok(Project {
        title: crate::meta::one_line(p["title"].as_str().unwrap_or(&slug)),
        icon_url: p["icon_url"].as_str().map(str::to_string),
        license: p["license"]["id"].as_str().unwrap_or_default().to_string(),
        source_url: p["source_url"].as_str().map(str::to_string),
        slug,
    })
}

/// The report when `project`'s license stops the check, before anything is downloaded.
pub fn stopped(project: &Project, private: bool) -> Option<Checked> {
    if private && crate::license::check(&project.license).private {
        return None;
    }
    let report = crate::check(&Library::default(), &project.license, None).ok()?;
    Some(Checked {
        slug: project.slug.clone(),
        title: project.title.clone(),
        icon_url: project.icon_url.clone(),
        version: None,
        file: None,
        games: Vec::new(),
        report,
    })
}

/// The version to check from Modrinth's list `versions` (the answer of [`versions_url`]); `p` is
/// the project's own answer, for saying which loaders it has when none fits.
pub fn plan(
    p: &serde_json::Value,
    project: Project,
    versions: &serde_json::Value,
    game: Option<&str>,
    max_jar: u64,
) -> Result<Resolved, String> {
    let v = versions.as_array().and_then(|v| pick(v)).ok_or_else(|| {
        let loaders: Vec<&str> = p["loaders"].as_array().into_iter().flatten().filter_map(|l| l.as_str()).collect();
        no_version(&project.title, game, &loaders)
    })?;
    let files = v["files"].as_array().ok_or("the version has no files")?;
    let file = files.iter().find(|f| f["primary"].as_bool() == Some(true)).or(files.first()).ok_or("the version has no files")?;
    let file_name = file["filename"].as_str().unwrap_or("mod.jar").to_string();
    let size = file["size"].as_u64().unwrap_or(0);
    if size > max_jar {
        return Err(format!("{file_name} is {} MB, more than Hopper downloads ({} MB)", size >> 20, max_jar >> 20));
    }
    let file_url = file["url"].as_str().ok_or("no file url")?.to_string();
    if !file_url.starts_with("https://cdn.modrinth.com/") {
        return Err("the file isn't on Modrinth's CDN".into());
    }
    let id = v["id"].as_str().unwrap_or_default().to_string();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("Modrinth gave a version without a usable id".into());
    }
    let number = v["version_number"].as_str().unwrap_or_default().to_string();
    let sha512 = file["hashes"]["sha512"].as_str().map(str::to_string);
    Ok(Resolved::Ready(project, Version { id, number, file_name, file_url, size, sha512, games: games_of(v) }))
}

/// The Minecraft versions in Modrinth's answer for one version of a project.
pub(crate) fn games_of(version: &serde_json::Value) -> Vec<String> {
    version["game_versions"].as_array().into_iter().flatten().filter_map(|g| g.as_str().map(str::to_string)).collect()
}

/// Raise it whenever [`slim`] keeps something else of the same jar: jars saved before ([`crate::jars::Jars`]) aren't
/// used then.
pub const SLIM_VERSION: u32 = 2;

/// Whether Hopper reads this jar entry: classes, the loader's metadata, the license, the English
/// language file. Textures, sounds, models and the rest are left out: only their folders are kept, empty.
fn kept(name: &str) -> bool {
    (name.ends_with(".class") && !name.starts_with("META-INF/"))
        || crate::meta::Files::wants(name)
        || license_file(name)
        || name.starts_with(SERVICES)
        || (name.starts_with("assets/") && name.ends_with("/lang/en_us.json"))
}

/// The folder whose files name the classes Java's `ServiceLoader` loads.
pub(crate) const SERVICES: &str = "META-INF/services/";

/// Whether this jar entry is a license file: `LICENSE`, `LICENCE.txt`, `license_demo`, `COPYING`... in
/// the top folder.
pub(crate) fn license_file(name: &str) -> bool {
    let starts = |word: &str| name.get(..word.len()).is_some_and(|start| start.eq_ignore_ascii_case(word));
    !name.contains('/') && !name.ends_with(".class") && ["LICENSE", "LICENCE", "COPYING"].into_iter().any(starts)
}

/// A copy of `jar` with only the entries Hopper reads, still compressed as they were (nothing
/// is unpacked). Bundled jars ([`crate::meta::Loader::bundles`]) are kept by name only, empty:
/// the checker lists them. Those it reads as the mod ([`crate::meta::Parts`]) are kept with what is
/// in them, slimmed the same way.
pub fn slim(jar: impl Read + Seek) -> Result<Vec<u8>, String> {
    slim_within(jar, &Limits::default())
}

pub(crate) fn slim_within(jar: impl Read + Seek, limits: &Limits) -> Result<Vec<u8>, String> {
    let mut zip = limits.open(jar)?;
    let loader = crate::meta::loader_in(&zip).unwrap_or_default();
    let text = metadata(&mut zip, loader.metadata_file(), limits).unwrap_or_default();
    let small = copy(zip, loader, limits, Some(&text), 0);
    limits.check()?;
    small
}

/// Whether an open jar has classes itself, next to those in the jars it bundles.
pub(crate) fn own_code<R: Read + Seek>(zip: &ZipArchive<R>) -> bool {
    zip.file_names().any(|n| n.ends_with(".class") && !n.starts_with("META-INF/"))
}

/// The classes in a jar Hopper read, and in the bundled ones it keeps ([`slim`]): `demo/Main`, without the
/// classes in them.
pub(crate) fn classes(jar: &[u8]) -> Result<BTreeSet<String>, String> {
    let limits = Limits::default();
    let mut zip = limits.open(std::io::Cursor::new(jar))?;
    let mut out = BTreeSet::new();
    let add = |out: &mut BTreeSet<String>, name: &str| {
        out.extend(name.strip_suffix(".class").filter(|n| !n.contains('$')).map(str::to_string));
    };
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| limits.check().err().unwrap_or(e.to_string()))?;
        let name = entry.name().to_string();
        add(&mut out, &name);
        if !name.ends_with(".jar") {
            continue;
        }
        let bytes = limits.unpack(entry, u64::MAX).map_err(|e| format!("{name}: {e}"))?;
        // One that isn't read is empty.
        if let Ok(inner) = limits.open(std::io::Cursor::new(&bytes)) {
            inner.file_names().for_each(|n| add(&mut out, n));
        }
    }
    limits.check()?;
    Ok(out)
}

/// The text of a file in a jar, when it has it.
fn metadata<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str, limits: &Limits) -> Option<String> {
    let bytes = limits.metadata(name, zip.by_name(name).ok()?).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// What Hopper reads of an open jar, which is in `depth` others. `code` is the metadata of a jar that is
/// read as the mod. Of any other, only that file is kept: the ids of the bundled mods are read from it.
fn copy<R: Read + Seek>(
    mut zip: ZipArchive<R>,
    loader: Loader,
    limits: &Limits,
    code: Option<&str>,
    depth: usize,
) -> Result<Vec<u8>, String> {
    let parts = (depth == 0).then(|| Parts::of(loader, own_code(&zip), code.unwrap_or_default()));
    // The mixin configs, which name the plugins Mixin starts.
    let configs = code.filter(|_| loader == Loader::Fabric).map(|text| crate::meta::starts(text).configs).unwrap_or_default();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let folders: BTreeSet<String> =
        zip.file_names().filter(|n| depth == 0 && !n.ends_with('/')).filter_map(crate::original::folder).collect();
    for folder in folders {
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        out.add_directory(folder, stored).map_err(|e| e.to_string())?;
    }
    for i in 0..zip.len() {
        // From the jar's list of files, so that what isn't kept isn't read.
        let Some(name) = zip.name_for_index(i).map(str::to_string) else { continue };
        let config = configs.contains(&name) && !loader.bundles(&name);
        let keep = if code.is_some() { config || kept(&name) } else { name == loader.metadata_file() };
        if keep {
            let file = zip.by_index_raw(i).map_err(|e| e.to_string())?;
            out.raw_copy_file(file).map_err(|e| format!("{name}: {e}"))?;
        } else if loader.bundles(&name) {
            let inner = bundled_mod(&mut zip, i, loader, parts.as_ref(), limits, depth + 1);
            let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            out.start_file(name, stored).map_err(|e| e.to_string())?;
            if let Some(inner) = inner {
                std::io::Write::write_all(&mut out, &inner).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(out.finish().map_err(|e| e.to_string())?.into_inner())
}

/// The bundled jar at `index`, slimmed: with its code when `parts` says it is read as the mod.
fn bundled_mod<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    index: usize,
    loader: Loader,
    parts: Option<&Parts>,
    limits: &Limits,
    depth: usize,
) -> Option<Vec<u8>> {
    if depth > crate::meta::MAX_BUNDLED {
        return None;
    }
    let file = zip.by_index(index).ok()?;
    let name = file.name().to_string();
    let bytes = limits.unpack(file, u64::MAX).ok()?;
    let mut inner = limits.open(std::io::Cursor::new(&bytes)).ok()?;
    let part = parts
        .and_then(|parts| metadata(&mut inner, loader.metadata_file(), limits).filter(|text| parts.read(&name, text).is_some()));
    copy(inner, loader, limits, part.as_deref(), depth).ok()
}

/// The report for a downloaded jar.
pub fn report(library: &Library, project: &Project, version: &Version, jar: &[u8], private: bool) -> Result<Checked, String> {
    let report = crate::check_for(library, &project.license, Some(jar), private).map_err(|e| e.0)?;
    Ok(Checked {
        slug: project.slug.clone(),
        title: project.title.clone(),
        icon_url: project.icon_url.clone(),
        version: Some(version.number.clone()),
        file: Some(version.file_name.clone()),
        games: version.games.clone(),
        report,
    })
}
