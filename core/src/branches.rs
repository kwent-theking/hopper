//! Which branch or tag of a repository has the source of a mod's file. Many mods keep one branch for each
//! Minecraft version, and their default branch is for another one than the file.

use crate::convert::copies::{self, Span};
use crate::meta::Loader;
use crate::modrinth::{Ref, Refs};
use std::collections::BTreeSet;

/// The branch or tag that has the source of version `version` of a mod for `game`, by their names. None if the
/// default branch is as good a guess as any.
pub fn fitting<'r>(refs: &'r Refs, version_of_mod: &str, game: &str, loader: Loader) -> Option<&'r Ref> {
    let game = copies::version(game)?;
    let words = |name: &str| -> BTreeSet<String> {
        let words = name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')).map(str::to_ascii_lowercase);
        let bare = words.map(|w| match w.strip_prefix("mc").or(w.strip_prefix('v')) {
            Some(rest) if rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_digit()) => rest.to_string(),
            _ => w,
        });
        bare.filter(|w| !matches!(w.as_str(), "" | "minecraft" | "version" | "ver" | "release")).collect()
    };
    let loaders = ["fabric", "neoforge", "forge", "quilt"];
    let others = |words: &BTreeSet<String>| {
        let own = words.contains(&loader.name().to_ascii_lowercase());
        !own && words.iter().any(|w| loaders.contains(&w.as_str()))
    };
    let for_game = |word: &str| copies::version(word).is_some_and(|v| Span { from: v.clone(), to: v }.holds(&game));
    let left = |words: &BTreeSet<String>| -> BTreeSet<String> {
        words.iter().filter(|w| !for_game(w) && !loaders.contains(&w.as_str())).cloned().collect()
    };

    // A tag of this very version, best one that also names the game.
    let wanted = left(&words(version_of_mod));
    let tags = refs.all.iter().filter(|r| r.tag).map(|r| (r, words(&r.name)));
    let tag = tags.filter(|(_, words)| !wanted.is_empty() && !others(words) && left(words) == wanted);
    if let Some((tag, _)) = tag.max_by_key(|(_, words)| words.len()) {
        return Some(tag);
    }

    // Branches named after Minecraft versions, without those for one change.
    let passing = ["feat", "feature", "fix", "l10n", "dependabot", "renovate", "revert", "backport", "test", "snapshot"];
    let branches = refs.all.iter().filter(|r| !r.tag).filter_map(|r| Some((r, words(&r.name), copies::span(&r.name)?.1)));
    let branches: Vec<_> = branches
        .filter(|(_, words, _)| !others(words) && !words.iter().any(|w| passing.contains(&w.as_str())) && left(words).len() < 4)
        .collect();
    let of_default = copies::span(&refs.default).map(|(_, span)| span);
    let mut spans: BTreeSet<&Span> = branches.iter().map(|(_, _, span)| span).collect();
    // `main` can be for any version: only a branch for this one, or for the one its patch is of, is better.
    if of_default.is_none() {
        spans.retain(|span| span.holds(&game) || (game.starts_with(&span.to[..span.to.len().min(2)]) && *span.to <= *game));
    }
    let spans = copies::wanted(&spans, &game);
    let best = branches.iter().filter(|(_, _, span)| spans.contains(span)).max_by_key(|(r, words, span)| {
        let own = words.contains(&loader.name().to_ascii_lowercase());
        (span.from.len() + span.to.len(), r.name == refs.default, own, std::cmp::Reverse(left(words).len()))
    });
    best.map(|(r, _, _)| *r).filter(|r| r.name != refs.default)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name of what is read, of these branches (the first is the default one) and tags.
    fn read<'n>(branches: &[&'n str], tags: &[&'n str], version: &str, loader: Loader) -> &'n str {
        let as_refs = |names: &[&str], tag| names.iter().map(|n| Ref { name: n.to_string(), tag }).collect::<Vec<_>>();
        let all = [as_refs(branches, false), as_refs(tags, true)].concat();
        let refs = Refs { default: branches[0].to_string(), all };
        let found = fitting(&refs, version, "26.4.1", loader).map_or(branches[0], |r| &r.name);
        branches.iter().chain(tags).find(|n| **n == found).unwrap()
    }

    #[test]
    fn the_tag_of_the_mods_version() {
        let tags = &["1.2.3+1.21.1", "v1.2.3+26.4", "v1.2.3+26.4-neoforge", "v1.2.30+26.4", "1.2.3-beta.1+26.4", "other-1.2.3"];
        for version in ["1.2.3", "1.2.3+mc26.4.1", "1.2.3+26.4-fabric"] {
            assert_eq!(read(&["main", "26.4"], tags, version, Loader::Fabric), "v1.2.3+26.4", "{version}");
        }
        assert_eq!(read(&["main"], tags, "1.2.3", Loader::NeoForge), "v1.2.3+26.4-neoforge");
        assert_eq!(read(&["main"], tags, "1.2.3-beta.1", Loader::Fabric), "1.2.3-beta.1+26.4");
        assert_eq!(read(&["main"], &["v26.4.2-mc26.4.x"], "26.4.2", Loader::Fabric), "v26.4.2-mc26.4.x");
        assert_eq!(read(&["main"], tags, "2.0.0", Loader::Fabric), "main");
    }

    #[test]
    fn the_branch_of_the_minecraft_version() {
        let read = |branches: &[&'static str]| read(branches, &[], "2.0.0", Loader::Fabric);
        assert_eq!(read(&["main", "1.20.1", "26.3", "26.4.x"]), "26.4.x");
        assert_eq!(read(&["1.20.1", "26.x", "feat/26.4-new-screen", "26.4/dev"]), "26.4/dev");
        assert_eq!(read(&["1.20.1", "neoforge-26.4", "fabric-26.4"]), "fabric-26.4");
        // The default branch is as good.
        assert_eq!(read(&["mc/26.4", "26.4"]), "mc/26.4");
        assert_eq!(read(&["main", "26.3.0", "26.4.0"]), "26.4.0");
        // None for this version: `main` may be for it, `1.20.1` isn't.
        assert_eq!(read(&["main", "1.21.1", "26.3"]), "main");
        assert_eq!(read(&["1.20.1", "1.21.1", "26.3", "26.9"]), "26.3");
        assert_eq!(read(&["main", "l10n_26.4"]), "main");
    }
}
