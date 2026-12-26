//! One copy of each class. A repository can hold a class many times: once per Minecraft version
//! (`versions/26.4/`, `fabric-1.21.6/`), once per loader, or left over from an older build. A jar holds one
//! class of a name, so only the copy for the ported version is converted.

use super::JavaFile;
use crate::meta::Loader;
use std::collections::{BTreeMap, BTreeSet};

/// A Minecraft version as its numbers: `26.4.1` is `[26, 4, 1]`, and `26.x` is `[26]`.
pub(crate) type Version = Vec<u32>;

/// The versions a folder is for: the first and the last.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Span {
    pub from: Version,
    pub to: Version,
}

impl Span {
    /// `26.4` is also for 26.4.1.
    pub fn holds(&self, game: &[u32]) -> bool {
        *game >= *self.from && (*game <= *self.to || game.starts_with(&self.to))
    }
}

/// Where a file is, without its package's folders.
struct Place {
    /// The file's package and name: its class.
    class: (String, String),
    /// Its source folder: `versions/26.4/src/main/java`.
    root: String,
    /// The folder there that is named after Minecraft versions: its path without them, and the versions.
    versions: Option<(String, Span)>,
}

/// `1201` and `2612`: 1.20.1 and 26.1.2 without their dots. Before 1.14 there was no Fabric.
fn undotted(digits: &str) -> Option<Version> {
    if !(3..=5).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (first, minor, patch) = match digits.strip_prefix('1') {
        Some(rest) => (1, &rest[..2], &rest[2..]),
        None => (digits[..2].parse().ok()?, &digits[2..3], &digits[3..]),
    };
    let minor = minor.parse().ok()?;
    let fits = if first == 1 { (14..=21).contains(&minor) } else { (26..40).contains(&first) && minor > 0 && patch.len() < 2 };
    let patch = if patch.is_empty() { None } else { Some(patch.parse().ok()?) };
    fits.then(|| [Some(first), Some(minor), patch].into_iter().flatten().collect())
}

/// `1.21.6`, `v1_21_6`, `mc26.4`, `26.x` or `1216` as numbers; none for anything else.
pub(crate) fn version(word: &str) -> Option<Version> {
    let word = word.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    if let Some(version) = undotted(word) {
        return Some(version);
    }
    let mut parts: Vec<&str> = word.split(['.', '_']).collect();
    if parts.len() < 2 {
        return None;
    }
    parts.pop_if(|last| *last == "x");
    let numbers = parts.iter().map(|p| p.parse().ok()).collect::<Option<Version>>()?;
    (numbers[0] == 1 || numbers[0] >= 26).then_some(numbers)
}

/// The versions a folder's name has (`fabric-1.21.9-1.21.11`), and the name without them.
pub(crate) fn span(folder: &str) -> Option<(String, Span)> {
    let words = folder.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'));
    let (versions, names): (Vec<_>, Vec<_>) = words.map(|w| (w, version(w))).partition(|(_, v)| v.is_some());
    let versions: BTreeSet<Version> = versions.into_iter().filter_map(|(_, v)| v).collect();
    let span = Span { from: versions.first()?.clone(), to: versions.last()?.clone() };
    Some((names.into_iter().map(|(w, _)| w).collect::<Vec<_>>().join("-"), span))
}

impl Place {
    fn of(file: &JavaFile) -> Place {
        let package = file.text.lines().find_map(|l| l.trim_start().strip_prefix("package "));
        let package = package.and_then(|p| p.split(';').next()).unwrap_or("").trim();
        let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
        let root = folder.strip_suffix(&package.replace('.', "/")).map_or(folder, |r| r.trim_end_matches('/'));
        let folders: Vec<&str> = root.split('/').collect();
        let versions = folders.iter().enumerate().rev().find_map(|(i, f)| {
            let (rest, span) = span(f)?;
            Some((format!("{}/{rest}", folders[..i].join("/")), span))
        });
        Place { class: (package.to_string(), name.to_string()), root: root.to_string(), versions }
    }

    /// How good a copy this is, the best first: for the very version, for it among others, for none in
    /// particular, for another; then the loader's own; then one in a source folder.
    fn rank(&self, game: &[u32], loader: Loader) -> (u8, usize, bool, bool) {
        let (kind, wide) = match &self.versions {
            Some((_, span)) if span.from == game || span.to == game => (0, 0),
            Some((_, span)) if span.holds(game) => (1, usize::MAX - span.from.len()),
            None => (2, 0),
            Some(_) => (3, 0),
        };
        let has = |folder: &str| self.root.split(['/', '-']).any(|f| f.eq_ignore_ascii_case(folder));
        (kind, wide, !has(loader.name()), !has("src"))
    }
}

/// Of the versions there are folders for, the ones to read for `game`: those that hold it, or else the last
/// before it, or else the first.
pub(crate) fn wanted<'a>(spans: &BTreeSet<&'a Span>, game: &[u32]) -> BTreeSet<&'a Span> {
    let holding: BTreeSet<&Span> = spans.iter().copied().filter(|s| s.holds(game)).collect();
    if !holding.is_empty() {
        return holding;
    }
    let before = spans.iter().copied().filter(|s| *s.to < *game).max_by_key(|s| &s.to);
    before.or(spans.first().copied()).into_iter().collect()
}

/// `files` without the classes of other Minecraft versions than `game`, where the repository has a folder
/// for each, and with one file for each class.
pub fn one_of_each(files: Vec<JavaFile>, game: &str, loader: Loader) -> Vec<JavaFile> {
    let Some(game) = version(game) else { return files };
    let places: Vec<Place> = files.iter().map(Place::of).collect();
    let mut folders: BTreeMap<&str, BTreeSet<&Span>> = BTreeMap::new();
    for (folder, span) in places.iter().filter_map(|p| p.versions.as_ref()) {
        folders.entry(folder).or_default().insert(span);
    }
    let folders: BTreeMap<&str, BTreeSet<&Span>> = folders.into_iter().map(|(f, spans)| (f, wanted(&spans, &game))).collect();

    let mut best: BTreeMap<&(String, String), usize> = BTreeMap::new();
    for (i, place) in places.iter().enumerate() {
        if place.versions.as_ref().is_some_and(|(folder, span)| !folders[folder.as_str()].contains(span)) {
            continue;
        }
        let kept = best.entry(&place.class).or_insert(i);
        if place.rank(&game, loader) < places[*kept].rank(&game, loader) {
            *kept = i;
        }
    }
    let kept: BTreeSet<usize> = best.into_values().collect();
    files.into_iter().enumerate().filter(|(i, _)| kept.contains(i)).map(|(_, f)| f).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_without_dots() {
        assert_eq!(version("1201"), Some(vec![1, 20, 1]));
        assert_eq!(version("12111"), Some(vec![1, 21, 11]));
        assert_eq!(version("mc263"), Some(vec![26, 3]));
        assert_eq!(version("2612"), Some(vec![26, 1, 2]));
        for other in ["100", "2024", "260", "12", "1300", "26123", "fabric"] {
            assert_eq!(version(other), None, "{other}");
        }
    }

    /// The paths kept of `paths`, each a file of the package its folders after `java/` name.
    fn kept(paths: &[&str], game: &str, loader: Loader) -> Vec<String> {
        let files = paths
            .iter()
            .map(|p| {
                let class = p.split_once("/java/").or_else(|| p.split_once("remappedSrc/")).unwrap().1;
                let package = class.rsplit_once('/').unwrap().0.replace('/', ".");
                JavaFile { path: p.to_string(), text: format!("// A made-up class.\npackage {package};\n\nclass A {{}}\n") }
            })
            .collect();
        one_of_each(files, game, loader).into_iter().map(|f| f.path).collect()
    }

    const VERSIONS: &[&str] = &[
        "src/main/java/demo/Main.java",
        "src/main/java/demo/Other.java",
        "versions/1.21.9-1.21.11/src/main/java/demo/Main.java",
        "versions/26.4/src/main/java/demo/Main.java",
        "versions/shared/26.x/src/main/java/demo/Main.java",
    ];

    #[test]
    fn the_copy_in_the_versions_own_folder_wins() {
        let main = |game| kept(VERSIONS, game, Loader::Fabric).into_iter().find(|p| p.ends_with("Main.java")).unwrap();
        assert_eq!(main("26.4"), VERSIONS[3]);
        assert_eq!(main("26.4.1"), VERSIONS[3]);
        assert_eq!(main("26.3"), VERSIONS[4]);
        assert_eq!(main("1.21.10"), VERSIONS[2]);
        assert_eq!(kept(VERSIONS, "26.4.1", Loader::Fabric), [VERSIONS[1], VERSIONS[3]]);
    }

    #[test]
    fn classes_only_another_version_has_are_left_out() {
        let paths = [
            "mc/1.20.1/src/main/java/demo/Old.java",
            "mc/26.2/src/main/java/demo/Older.java",
            "mc/26.3/src/main/java/demo/New.java",
            "mc/27.1/src/main/java/demo/Later.java",
        ];
        assert_eq!(kept(&paths, "26.3", Loader::Fabric), [paths[2]]);
        // No folder for it: the one for the version before.
        assert_eq!(kept(&paths, "26.4.1", Loader::Fabric), [paths[2]]);
        // Nor one for a version before it.
        assert_eq!(kept(&paths, "1.19.2", Loader::Fabric), [paths[0]]);
    }

    #[test]
    fn a_folder_is_named_after_its_versions_in_many_ways() {
        let paths = [
            "fabric-1.21.9-1.21.10/src/main/java/demo/A.java",
            "fabric-26.1-26.1.2/src/main/java/demo/A.java",
            "legacy/src/v1_20_1/java/demo/B.java",
            "legacy/src/v26_1/java/demo/B.java",
            "versions/1.20.1-fabric/src/main/java/demo/C.java",
            "versions/mc26.1/src/main/java/demo/D.java",
            "versions/mc26.2/src/main/java/demo/D.java",
        ];
        assert_eq!(kept(&paths, "26.1.1", Loader::Fabric), [paths[1], paths[3], paths[4], paths[5]]);
    }

    #[test]
    fn a_package_named_after_a_version_is_the_mods_own() {
        let paths = ["src/main/java/demo/v1_20_1/A.java", "src/main/java/demo/v1_21/A.java", "lib-2.5/src/main/java/lib/A.java"];
        assert_eq!(kept(&paths, "26.4.1", Loader::Fabric), paths);
    }

    #[test]
    fn a_loaders_own_copy_and_never_a_leftover() {
        let paths = [
            "common/src/main/java/demo/A.java",
            "Fabric/src/main/java/demo/A.java",
            "neoforge/src/main/java/demo/A.java",
            "remappedSrc/demo/B.java",
            "src/main/java/demo/B.java",
        ];
        assert_eq!(kept(&paths, "26.3", Loader::Fabric), [paths[1], paths[4]]);
        assert_eq!(kept(&paths, "26.3", Loader::NeoForge), [paths[2], paths[4]]);
    }
}
