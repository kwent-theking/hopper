//! Which of a mod's classes its own starting points lead to. Code for another mod that none of them
//! leads to (a JEI plugin, a config screen provider) is only used when that other mod is there.
//!
//! Only names are followed, so a class that is named but guarded (`isModLoaded`) counts as led to. A
//! name the mod puts together while running can't be seen.

use crate::classfile::ClassInfo;
use std::collections::{BTreeMap, BTreeSet};

/// The entry points Fabric Loader and Mod Menu call. Others are another mod's, which calls them when it's
/// there, unless the mod calls them itself: then it has their key as a text.
pub(crate) const ENTRY_POINTS: &[&str] = &["main", "client", "server", "preLaunch", "modmenu"];
/// The packages of the services NeoForge and Forge load while they start, such as a mod's own `IModFileReader`.
const LOADERS: &[&str] = &["net.neoforged.", "net.minecraftforge.", "cpw.mods.", "org.spongepowered.asm."];
/// The list of a mod's annotations. A mod that reads it can start its classes by annotations of its own.
const ANNOTATIONS: &[&str] =
    &["net.neoforged.neoforgespi.language.ModFileScanData", "net.minecraftforge.forgespi.language.ModFileScanData"];
/// Of the classes read, at least this share (in percent) has to be led to. With less, the mod starts in a
/// way Hopper doesn't see, or is itself a part for another mod, so nothing is called optional. In 712 real
/// mods, those that start in another way had up to 40, and support on the side had 58 to 98. It doesn't
/// tell every mod made for another: many have more, and most of those say that they require it.
const ENOUGH: usize = 75;
/// The share when the classes that other mods start are left out of the rest: it is known what starts those. It
/// stays above the 40 of the mods that start in another way.
const ENOUGH_WITH_PLUGINS: usize = 50;
/// The most links between classes kept. The most seen in those mods: 22,380. With more, nothing is called optional.
const MAX_LINKS: usize = 1_000_000;
/// The most memory the names in them may take, each kept once. The most seen: 0.6 MB. With more, nothing is called optional.
const MAX_NAMES: usize = 32 << 20;

/// The classes read and the names each uses. Which names are the mod's own is only known once every jar is
/// read, so [`Links::only_optional`] decides that.
#[derive(Default)]
pub(crate) struct Links {
    ids: BTreeMap<String, u32>,
    names: usize,
    links: Vec<(u32, u32)>,
    /// Links that only count when they lead to a class of the mod, or to the key of an entry point.
    maybe: Vec<(u32, u32)>,
    /// The interface of a service and a class that is loaded for it.
    services: Vec<(u32, u32)>,
    /// The keys of entry points outside [`ENTRY_POINTS`], and a class each starts.
    keys: Vec<(u32, u32)>,
    starts: BTreeSet<u32>,
    /// The classes another mod starts because of their annotation.
    plugins: BTreeSet<u32>,
    read: BTreeSet<u32>,
    /// Something couldn't be followed, so nothing is called optional.
    unsure: bool,
}

impl Links {
    /// The number a name is kept as. None once there are too many.
    fn id(&mut self, name: &str) -> Option<u32> {
        if let Some(&id) = self.ids.get(name) {
            return Some(id);
        }
        self.names += name.len() + 64;
        if self.names > MAX_NAMES {
            self.unsure = true;
            return None;
        }
        let id = self.ids.len() as u32;
        self.ids.insert(name.into(), id);
        Some(id)
    }

    /// The numbers of two names, when there is room for another link.
    fn pair(&mut self, from: &str, to: &str) -> Option<(u32, u32)> {
        if self.links.len() + self.maybe.len() + self.services.len() >= MAX_LINKS {
            self.unsure = true;
        }
        if self.unsure { None } else { Some((self.id(from)?, self.id(to)?)) }
    }

    /// Adds a class of the mod: `uses` are the names it uses that are the mod's or another mod's, `maybe`
    /// those that only count when they turn out to be the mod's.
    pub fn class(&mut self, name: &str, uses: &BTreeSet<&str>, maybe: &BTreeSet<&str>, start: bool) {
        let Some(id) = self.id(name) else { return };
        self.read.insert(id);
        if start {
            self.starts.insert(id);
        }
        for to in uses {
            let link = self.pair(name, to);
            self.links.extend(link);
        }
        for to in maybe {
            let link = self.pair(name, to);
            self.maybe.extend(link);
        }
    }

    /// Nothing is called optional from here on.
    pub fn give_up(&mut self) {
        self.unsure = true;
    }

    /// Adds a class the loader or Mixin starts.
    pub fn start(&mut self, class: &str) {
        if let Some(id) = self.id(class) {
            self.starts.insert(id);
        }
    }

    /// Adds a class another mod starts, when that one is there.
    pub fn plugin(&mut self, class: &str) {
        if let Some(id) = self.id(class) {
            self.plugins.insert(id);
        }
    }

    /// Adds a class that whoever calls the entry points of `key` starts.
    pub fn entry_point(&mut self, key: &str, class: &str) {
        let link = self.pair(key, class);
        self.keys.extend(link);
    }

    /// Adds a `META-INF/services` file: whoever loads the service `name` leads to the classes listed.
    pub fn service(&mut self, name: &str, list: &str) {
        let classes = list.lines().map(|l| l.split('#').next().unwrap_or_default().trim()).filter(|l| !l.is_empty());
        for class in classes {
            if LOADERS.iter().any(|p| name.starts_with(p)) {
                self.start(class);
            }
            let Some(link) = self.pair(name, class) else { return };
            self.services.push(link);
        }
    }

    /// Whether the classes in `outside`, which aren't the mod's, are only used by classes that nothing the
    /// mod starts leads to. `own` are the mod's classes. With `library`, the jar has another in it that
    /// wasn't read, which can be what calls an entry point.
    pub fn only_optional<'a>(&self, outside: impl Iterator<Item = &'a String>, own: &BTreeSet<String>, library: bool) -> bool {
        if self.unsure {
            return false;
        }
        let mine: BTreeSet<u32> = self.ids.iter().filter(|(name, _)| own.contains(*name)).map(|(_, &id)| id).collect();
        let keys: BTreeSet<u32> = self.keys.iter().map(|&(key, _)| key).collect();
        let maybe = self.maybe.iter().filter(|(_, to)| mine.contains(to) || keys.contains(to));
        // Only the mod's own service: another mod's is loaded by that mod.
        let services = self.services.iter().filter(|(service, class)| mine.contains(service) && mine.contains(class));
        let mut next: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for &(from, to) in self.links.iter().chain(maybe).chain(services).chain(&self.keys) {
            next.entry(from).or_default().push(to);
        }
        let follow = |mut led_to: BTreeSet<u32>, mut todo: Vec<u32>| {
            while let Some(class) = todo.pop() {
                if led_to.insert(class) {
                    todo.extend(next.get(&class).into_iter().flatten().filter(|to| !led_to.contains(to)));
                }
            }
            led_to
        };
        let led_to = follow(BTreeSet::new(), self.starts.iter().copied().collect());
        if library && !keys.is_subset(&led_to) {
            return false;
        }
        let count = |led_to: &BTreeSet<u32>| self.read.intersection(led_to).count();
        let (share, all) = (count(&led_to) * 100, self.read.len());
        // What other mods start, and what only that leads to.
        let others = follow(led_to.clone(), self.plugins.iter().chain(&keys).copied().collect());
        let rest = all - (count(&others) - count(&led_to));
        let enough = share >= all * ENOUGH || share >= rest * ENOUGH && share >= all * ENOUGH_WITH_PLUGINS;
        let mut used = outside.filter_map(|c| self.ids.get(c)).peekable();
        used.peek().is_some() && enough && used.all(|c| !led_to.contains(c))
    }
}

/// Whether this class can start others by annotations Hopper doesn't know.
pub(crate) fn reads_annotations(class: &ClassInfo) -> bool {
    class.refs.iter().any(|r| ANNOTATIONS.contains(&r.class.as_str()))
}

/// Whether Mixin itself starts this class: a mixin, or a plugin for a mixin config that `fabric.mod.json`
/// doesn't list. Mixins into other mods count too: a mod that patches one can be there only for that.
pub(crate) fn started_by_mixin(class: &ClassInfo) -> bool {
    let plugin = "org.spongepowered.asm.mixin.extensibility.IMixinConfigPlugin";
    class.mixin.is_some() || class.refs.iter().any(|r| r.class == plugin)
}
