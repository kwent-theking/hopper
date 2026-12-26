//! The mod's own files that aren't code: textures, models, sounds, recipes, tags. The game reads them from the
//! original's jar, which the port's manifest names (`[[jar]]`): nothing of them is copied into the port.

use crate::builds::{Build, Target};
use crate::generate::toml_str;
use std::collections::BTreeSet;
use std::fmt::Write;

/// The folder of such a file in a jar: `assets/demo/textures`, `data/demo/recipe`. None for other files.
pub(crate) fn folder(name: &str) -> Option<String> {
    let mut parts = name.split('/');
    let (top, namespace, kind) = (parts.next()?, parts.next()?, parts.next()?);
    parts.next()?;
    let plain = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b));
    let content = matches!(top, "assets" | "data") && plain(namespace) && plain(kind);
    content.then(|| format!("{top}/{namespace}/{kind}"))
}

/// The folders of a namespace that the game itself reads, in Minecraft 26.3, and the names some had before 1.21,
/// which mods for several versions still bring along.
const GAME_FOLDERS: &[(&str, &[&str])] = &[
    (
        "assets",
        &[
            "atlases",
            "blockstates",
            "equipment",
            "font",
            "items",
            "lang",
            "models",
            "particles",
            "post_effect",
            "shaders",
            "sounds",
            "texts",
            "textures",
            "waypoint_style",
        ],
    ),
    (
        "data",
        &[
            "advancement",
            "advancements",
            "banner_pattern",
            "block_transformer",
            "cat_sound_variant",
            "cat_variant",
            "chat_type",
            "chicken_sound_variant",
            "chicken_variant",
            "context_float_provider",
            "context_int_provider",
            "cow_sound_variant",
            "cow_variant",
            "damage_type",
            "datapacks",
            "decorated_pot_pattern",
            "dialog",
            "dimension",
            "dimension_type",
            "enchantment",
            "enchantment_provider",
            "frog_variant",
            "function",
            "functions",
            "instrument",
            "item_modifier",
            "item_modifiers",
            "jukebox_song",
            "loot_table",
            "loot_tables",
            "painting_variant",
            "pig_sound_variant",
            "pig_variant",
            "predicate",
            "predicates",
            "recipe",
            "recipes",
            "slot_source",
            "structure",
            "structures",
            "sulfur_cube_archetype",
            "tags",
            "test_environment",
            "test_instance",
            "timeline",
            "trade_set",
            "trial_spawner",
            "trim_material",
            "trim_pattern",
            "villager_trade",
            "wolf_sound_variant",
            "wolf_variant",
            "world_clock",
            "worldgen",
            "zombie_nautilus_variant",
        ],
    ),
];

/// The folders in a jar that the game doesn't read, but another mod can: `data/demo/puffish_skills`.
pub(crate) fn for_others<'n>(names: impl Iterator<Item = &'n str>) -> Vec<String> {
    let folders: BTreeSet<String> = names.filter_map(folder).collect();
    let read = |f: &String| {
        let (top, kind) = (f.split('/').next().unwrap_or_default(), f.rsplit('/').next().unwrap_or_default());
        GAME_FOLDERS.iter().any(|(t, kinds)| *t == top && kinds.contains(&kind))
    };
    folders.into_iter().filter(|f| !read(f)).collect()
}

/// What a port takes of the original's jar.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Original {
    /// The start of the paths of what it takes; none for the whole jar.
    take: Option<Vec<String>>,
    /// The data it leaves out.
    left: Vec<String>,
}

/// `code`: the mod has some that does something (see [`crate::Scan::only_files`]). Until it is ported, the blocks
/// and items that its data names are missing. In a recipe, a loot table or an advancement that only costs that file,
/// but a missing name in a tag makes the game drop the whole tag, vanilla's too, and one in a registry stops the
/// game. The game also refuses some of vanilla's files that need the mod's code. None when there is nothing to take,
/// or `build` can't take only a part.
pub(crate) fn original<'n>(names: impl Iterator<Item = &'n str>, code: bool, build: &Build) -> Option<Original> {
    let folders: BTreeSet<String> = names.filter_map(folder).collect();
    // Horizon's `take` came on 2026-11-24.
    let parts = build.target == Target::Horizon && build.date.as_str() >= "2026-11-24";
    if !code {
        return (!folders.is_empty()).then(|| Original { take: None, left: Vec::new() });
    }
    // The port has the English texts itself, so they alone aren't worth the jar.
    let folders: BTreeSet<String> = folders.into_iter().filter(|f| !(f.starts_with("assets/") && f.ends_with("/lang"))).collect();
    if folders.is_empty() || !parts {
        return None;
    }
    let (mut take, mut left) = (BTreeSet::new(), Vec::new());
    for f in folders {
        let (start, kind) = f.rsplit_once('/').unwrap_or_default();
        match (start, kind) {
            ("assets/minecraft", "atlases" | "textures") => _ = take.insert(f),
            ("assets/minecraft", _) => {}
            _ if start.starts_with("assets/") => _ = take.insert(start.to_string()),
            ("data/minecraft", _) => left.push(f),
            (_, "recipe" | "loot_table" | "advancement") => _ = take.insert(f),
            _ => left.push(f),
        }
    }
    (!take.is_empty() || !left.is_empty()).then(|| Original { take: Some(take.into_iter().collect()), left })
}

fn list(paths: &[String]) -> String {
    paths.iter().map(|p| toml_str(p)).collect::<Vec<_>>().join(", ")
}

impl Original {
    /// For the manifest: the jar with this hash, of the mod `id`. None if the game wouldn't take the id.
    pub fn manifest(&self, id: &str, version: &str, sha512: &str) -> Option<String> {
        let plain = id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-".contains(&b));
        let hash = sha512.len() == 128 && sha512.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let starts = !id.contains('-') || id.starts_with(|c: char| c.is_ascii_lowercase());
        if !(plain && starts && (2..=64).contains(&id.len()) && !version.is_empty() && hash) {
            return None;
        }
        let table = format!("[[jar]]\nid = {}\nversion = {}\nsha512 = {}\n", toml_str(id), toml_str(version), toml_str(sha512));
        let mut s = "\n# The original's own files, such as textures or recipes. The game reads them from its jar, which players get\n# from Modrinth: they aren't copied into this project.\n".to_string();
        let taken = self.take.as_deref().unwrap_or_default();
        if !self.left.is_empty() {
            s += "# TODO: the data below is left out. Add it to `take` once the port has the blocks, items and other things it\n# names: until then it can break the game's own tags, or stop the game.\n";
            if !taken.is_empty() {
                let _ = writeln!(s, "#   {}", list(&self.left));
            }
        }
        if self.take.is_some() && taken.is_empty() {
            s.extend(format!("{table}take = [{}]", list(&self.left)).lines().map(|l| format!("# {l}\n")));
            return Some(s);
        }
        s += &table;
        if !taken.is_empty() {
            let _ = writeln!(s, "take = [{}]", list(taken));
        }
        Some(s)
    }

    /// For the README, when it takes something.
    pub fn readme(&self, target: Target) -> Option<String> {
        let t = target.id();
        let taken = self.take.as_deref().unwrap_or_default();
        let what = match (&self.take, self.left.is_empty()) {
            (None, _) => {
                "The original has no code that does anything in the game, only files, so this may be the whole port: test it in game."
            }
            (Some(_), _) if taken.is_empty() => return None,
            (Some(_), true) => "The port uses the original's own files, such as textures or recipes.",
            (Some(_), false) => {
                "The port uses the original's own files, such as textures or recipes, but not yet its tags and the other data that needs the original's blocks and items."
            }
        };
        let takes: String = taken.iter().map(|take| format!(" --take {take}")).collect();
        Some(format!(
            "## The original's files\n\n{what} The game reads them from the original's jar, named in `{t}-mod.toml`; they aren't copied into this project. To test the port, download that jar and run this once, so that `cargo {t}-mod run` finds it:\n\n```sh\ncargo {t}-mod use-jar path/to/the-original.jar{takes}\n```\n"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builds;

    #[test]
    fn what_a_port_takes_of_the_original() {
        let newest = builds::newest(Target::Horizon);
        let names = [
            "demo/Main.class",
            "assets/demo/icon.png",
            "assets/demo/lang/de_de.json",
            "assets/demo/textures/block/a.png",
            "assets/demo/models/block/a.json",
            "assets/minecraft/atlases/blocks.json",
            "assets/minecraft/items/shield.json",
            "data/demo/recipe/a.json",
            "data/demo/tags/item/a.json",
            "data/minecraft/tags/block/mineable/pickaxe.json",
        ];
        let of = |code, build| original(names.into_iter(), code, build);
        let some = of(true, newest).unwrap();
        assert_eq!(some.take.as_deref().unwrap(), ["assets/demo", "assets/minecraft/atlases", "data/demo/recipe"]);
        assert_eq!(some.left, ["data/demo/tags", "data/minecraft/tags"]);
        assert_eq!(of(false, newest).unwrap(), Original { take: None, left: Vec::new() });
        // Builds that take a whole jar or nothing.
        for build in [&builds::all(Target::Horizon)[0], builds::newest(Target::Sunrise)] {
            assert_eq!(of(true, build), None);
            assert!(of(false, build).is_some());
        }
        // Texts alone: worth it only when there is nothing else, as in a translation.
        assert_eq!(original(names[..3].iter().copied(), true, newest), None);
        assert!(original(names[..3].iter().copied(), false, newest).is_some());
        assert_eq!(original(names[..2].iter().copied(), false, newest), None);
        // Folders only another mod reads.
        assert!(for_others(names.into_iter()).is_empty());
        let others = ["data/demo/puffish_skills/a.json", "assets/demo/optifine/cit/a.png", "assets/demo/recipe/a.json"];
        assert_eq!(for_others(others.into_iter()), ["assets/demo/optifine", "assets/demo/recipe", "data/demo/puffish_skills"]);
        assert_eq!(original(["assets/a\"b/textures/a.png", "assets/demo/", "data/demo"].into_iter(), true, newest), None);

        let hash = "0a".repeat(64);
        let manifest = some.manifest("demo", "1.0", &hash).unwrap();
        let read: toml::Value = toml::from_str(&manifest).unwrap();
        assert_eq!(read["jar"][0]["take"].as_array().unwrap().len(), 3);
        assert!(manifest.contains("#   \"data/demo/tags\", \"data/minecraft/tags\"\n"), "{manifest}");
        // Only data that can't come yet: ready to be turned on.
        let data = original(["data/demo/tags/item/a.json"].into_iter(), true, newest).unwrap();
        let off = data.manifest("demo", "1.0", &hash).unwrap();
        assert!(off.lines().all(|l| l.is_empty() || l.starts_with('#')), "{off}");
        assert!(off.ends_with("# take = [\"data/demo/tags\"]\n") && data.readme(Target::Horizon).is_none(), "{off}");
        for (id, version, hash) in [("Demo", "1.0", &*hash), ("demo", "", &hash), ("demo", "1.0", "0a"), ("1-a", "1.0", &hash)] {
            assert_eq!(some.manifest(id, version, hash), None);
        }
    }
}
