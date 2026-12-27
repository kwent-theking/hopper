//! Hopper's checker: reads a Fabric or NeoForge mod's jar and says what of it maps to Horizon.
//!
//! [`check`] takes the mod's license and its jar's bytes. The license is checked first; the
//! jar is only read for a license that allows porting.

pub mod builds;
pub mod classfile;
#[cfg(feature = "convert")]
pub mod convert;
pub mod generate;
#[cfg(feature = "modrinth")]
pub mod jars;
pub mod library;
pub mod license;
mod limits;
pub mod meta;
pub mod mod_page;
#[cfg(feature = "modrinth")]
pub mod modrinth;
mod original;
#[cfg(all(feature = "modrinth", feature = "convert"))]
pub mod port;
mod reach;
#[cfg(feature = "modrinth")]
mod remote;

use builds::Target;
use classfile::Ref;
use library::{Library, Status};
use license::{LicenseCheck, Verdict};
use limits::{Limits, MAX_FILE};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Seek};

/// Packages whose names the library maps. Anything else (the mod's own code, Java, Kotlin,
/// other libraries) is left out of the report.
const MAPPED_PACKAGES: &[&str] = &[
    "net.minecraft.",
    "com.mojang.",
    "net.fabricmc.fabric.api.",
    "net.neoforged.neoforge.",
    "net.neoforged.bus.api.",
    "net.neoforged.fml.",
    "me.shedaniel.clothconfig2.",
    "me.shedaniel.autoconfig.",
    "dev.isxander.yacl3.",
    "com.terraformersmc.modmenu.",
    "fuzs.forgeconfigapiport.",
    "dev.architectury.",
    "eu.midnightdust.lib.",
    "com.electronwill.nightconfig.",
];

#[derive(Debug, Serialize)]
pub struct Report {
    pub license: LicenseCheck,
    /// Missing when the license stops the check: the jar isn't read.
    pub scan: Option<Scan>,
    pub verdict: Overall,
    /// Why the verdict is what it is, in a sentence.
    pub summary: String,
    /// Checked for a private port: the license stops porting, but the person read it and
    /// asked anyway (see [`LicenseCheck::private`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    /// The same mod on Sunrise: the rest of the report is for Horizon. Missing when the jar isn't
    /// read, and in a report [`Report::for_game`] made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sunrise: Option<OnSunrise>,
}

/// What a report says differently on Sunrise: some entries map to something else there, or have
/// another status, which can change the verdict.
#[derive(Debug, Serialize)]
pub struct OnSunrise {
    pub verdict: Overall,
    pub summary: String,
    /// [`Scan::mapped`], as it reads on Sunrise.
    pub mapped: Vec<Mapped>,
}

impl Report {
    /// The report for one game only: its verdict, summary and mappings, where Horizon's are.
    pub fn for_game(mut self, game: Target) -> Report {
        if let (Target::Sunrise, Some(on), Some(scan)) = (game, self.sunrise.take(), &mut self.scan) {
            self.verdict = on.verdict;
            self.summary = on.summary;
            scan.mapped = on.mapped;
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Overall {
    /// Hopper's port has all of it: the mod is only files (see [`Scan::only_files`]).
    FullyPortable,
    Easy,
    Partial,
    NeedsAPerson,
    CantPort,
}

#[derive(Debug, Default, Serialize)]
pub struct Scan {
    /// The loader the jar is made for.
    pub loader: meta::Loader,
    pub mod_id: String,
    pub name: String,
    pub version: String,
    /// `client`, `server` or `*` (both): from `fabric.mod.json`, or a NeoForge mod's `@Mod(dist = ...)`.
    pub environment: String,
    /// The licenses the jar itself states (see [`meta::Files::licenses`]), and those of the bundled
    /// mods in [`Scan::bundled_read`]. Not in the JSON: the one that counts is [`Report::license`].
    #[serde(skip)]
    pub stated_licenses: Vec<meta::Stated>,
    pub classes: usize,
    pub mixins: usize,
    /// The mod is only files, such as textures, recipes or translations: it has no code, or code that does nothing
    /// but write to the log (see [`idle`]). The game reads such files as they are, from the mod's own jar.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub only_files: bool,
    /// The folders of such a mod that the game doesn't read, but another mod can: `data/demo/puffish_skills`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_files: Vec<String>,
    /// Jars bundled inside (jar-in-jar).
    pub bundled: Vec<String>,
    /// The bundled jars read as the mod (see [`meta::Parts`]): the mod's own parts, or, when the jar
    /// has no code of its own, its copy for one Minecraft version and the jars shared by every copy.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bundled_read: Vec<String>,
    /// Where each of those is in the jar's list of files.
    #[serde(skip)]
    pub bundled_at: Vec<usize>,
    /// Bundled jars that weren't read, though their names say they might be part of the mod.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bundled_maybe: Vec<String>,
    pub obfuscated: bool,
    /// One row per library entry the mod uses.
    pub mapped: Vec<Mapped>,
    /// Classes the mod uses that the library doesn't know yet, with how many of their
    /// members it uses, most used first.
    pub unknown: Vec<Unknown>,
    /// Mixin targets the library doesn't know: `Class#method`.
    pub unknown_mixins: Vec<String>,
    /// Mixins into another mod's classes (or the mod's own): compatibility patches, needed only next to
    /// that other mod, so they don't count towards the verdict. `Class#method`.
    pub compat_mixins: Vec<String>,
    /// The other mods this one can't run without, from its metadata, but for those in its jar. The port needs something in their
    /// place, so with one the library doesn't map, the verdict is partial at best.
    pub requires: Vec<RequiredMod>,
    /// Code the mod uses that is in none of the classes read, nor the game's: another mod's, or in a
    /// bundled jar that wasn't read. Hopper can't say what a port needs in its place, so the verdict is partial at best.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_code: Vec<OtherCode>,
    /// The same, when nothing the mod itself starts leads to it (see [`reach`]): support for other mods,
    /// used only when they're there. It doesn't count. Either this or [`Scan::other_code`] is empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub optional_code: Vec<OtherCode>,
}

impl Scan {
    /// The bundled jars that weren't read.
    pub fn bundled_unread(&self) -> Vec<&str> {
        self.bundled.iter().filter(|b| !self.bundled_read.contains(b)).map(String::as_str).collect()
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct RequiredMod {
    pub id: String,
    /// The library maps this mod's names, so what the mod uses of it is in the report.
    pub known: bool,
}

/// The classes of one package a mod uses that Hopper didn't read: `net.caffeinemc.mods`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct OtherCode {
    pub package: String,
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Mapped {
    pub entry: String,
    /// The name the mod uses (`Class#member`), Fabric, NeoForge or Minecraft. Called `fabric` in
    /// the JSON the website reads, from when Hopper read Fabric mods only.
    pub fabric: String,
    /// What it becomes: on Sunrise in [`OnSunrise::mapped`], else on Horizon.
    pub horizon: String,
    pub status: Status,
    /// Missing, but the port can leave it out (see [`library::Info::minor`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub minor: bool,
    pub notes: String,
    /// How it is used: `call` (a reference in the code) or `mixin`.
    pub via: &'static str,
    /// Where real mods use it (see [`library::Info::seen_in`]). Only on Horizon: no Sunrise mod is listed yet.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub seen_in: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Unknown {
    pub class: String,
    pub members: Vec<String>,
}

#[derive(Debug)]
pub struct CheckError(pub String);

/// Checks a mod: `license` is its SPDX id (as Modrinth gives it), `jar` its Fabric or NeoForge jar. Pass no
/// jar to check only the license (Hopper downloads the jar only when the license allows it).
pub fn check(library: &Library, license: &str, jar: Option<&[u8]>) -> Result<Report, CheckError> {
    check_for(library, license, jar, false)
}

/// [`check`], for a private port when `private`: a license that stops porting but allows a
/// private port (custom or unknown) is read anyway. The survey never asks for this.
pub fn check_for(library: &Library, license: &str, jar: Option<&[u8]>, private: bool) -> Result<Report, CheckError> {
    let license = license::check(license);
    let private = license.verdict == Verdict::Stop && private && license.private;
    if license.verdict == Verdict::Stop && !private {
        return Ok(Report {
            summary: license.reason.clone(),
            license,
            scan: None,
            verdict: Overall::CantPort,
            private,
            sunrise: None,
        });
    }
    let Some(jar) = jar else {
        return Err(CheckError("the license allows porting, but no jar was given".into()));
    };
    let scan = scan(library, jar)?;
    let (verdict, summary) = judge(&scan, &scan.mapped, Target::Horizon);
    let mapped = on_sunrise(library, &scan.mapped);
    let (on_verdict, on_summary) = judge(&scan, &mapped, Target::Sunrise);
    let sunrise = Some(OnSunrise { verdict: on_verdict, summary: on_summary, mapped });
    Ok(Report { license, scan: Some(scan), verdict, summary, private, sunrise })
}

/// A scan's mappings as they are on Sunrise, sorted the same way.
fn on_sunrise(library: &Library, mapped: &[Mapped]) -> Vec<Mapped> {
    let mut rows: Vec<Mapped> = mapped
        .iter()
        .filter_map(|m| {
            let e = library.entry(&m.entry)?;
            let on = e.on(Target::Sunrise);
            Some(Mapped {
                horizon: Target::Sunrise.words(&on.shown),
                status: on.status,
                minor: e.info.minor && on.status == Status::Missing,
                notes: Target::Sunrise.words(on.notes),
                seen_in: vec![],
                ..m.clone()
            })
        })
        .collect();
    sort_rows(&mut rows);
    rows
}

/// What works first, then by entry.
fn sort_rows(rows: &mut [Mapped]) {
    rows.sort_by(|a, b| a.status.cmp(&b.status).then(a.entry.cmp(&b.entry)));
}

fn mapped(class: &str) -> bool {
    MAPPED_PACKAGES.iter().any(|p| class.starts_with(p))
}

/// The ids of the library mods in [`MAPPED_PACKAGES`], as mods write them in their metadata.
const MAPPED_MODS: &[&str] = &[
    "cloth-config",
    "cloth-config2",
    "cloth_config",
    "autoconfig1u",
    "yet_another_config_lib_v3",
    "yet-another-config-lib",
    "modmenu",
    "forgeconfigapiport",
    "architectury",
    "midnightlib",
];

/// The game, its loaders, Java and its libraries: a mixin into these patches the game itself, so it counts.
const GAME_PACKAGES: &[&str] = &[
    "net.minecraft.",
    "com.mojang.",
    "net.fabricmc.",
    "net.neoforged.",
    "java.",
    "javax.",
    "jdk.",
    "sun.",
    "com.sun.",
    "org.lwjgl.",
];

/// What comes with the game or a loader, or is a language's own: using it isn't using another mod.
const SHIPPED_PACKAGES: &[&str] = &[
    // Minecraft's libraries.
    "ca.weblite.objc.",
    "com.azure.json.",
    "com.google.common.",
    "com.google.errorprone.",
    "com.google.gson.",
    "com.ibm.icu.",
    "com.jcraft.",
    "com.microsoft.aad.",
    "io.netty.",
    "it.unimi.dsi.fastutil.",
    "joptsimple.",
    "net.jpountz.",
    "org.apache.commons.codec.",
    "org.apache.commons.compress.",
    "org.apache.commons.io.",
    "org.apache.commons.lang3.",
    "org.apache.logging.",
    "org.joml.",
    "org.jspecify.",
    "org.slf4j.",
    "oshi.",
    // The loaders', and Forge's: a jar for several loaders has code for each.
    "com.llamalad7.mixinextras.",
    "cpw.mods.",
    "net.minecraftforge.",
    "org.objectweb.asm.",
    "org.quiltmc.loader.",
    "org.spongepowered.asm.",
    // Guava, as the Mixin library repackages it.
    "org.spongepowered.include.",
    // Java's, Kotlin's and their annotations. A Kotlin mod names the mod it gets Kotlin from.
    "kotlin.",
    "kotlinx.",
    "org.intellij.lang.",
    "org.jetbrains.annotations.",
    "org.w3c.dom.",
    "org.xml.sax.",
    // Cloth Config's, one of [`MAPPED_MODS`].
    "me.shedaniel.cloth.",
    "me.shedaniel.math.",
];

/// What only NeoForge brings: maven-artifact (and Night Config, which the library maps). A Fabric mod has to bring
/// it itself.
const NEOFORGE_SHIPPED: &[&str] = &["org.apache.maven.artifact."];

/// Whether a class that isn't in [`MAPPED_PACKAGES`] is another mod's or a library's, unless the mod has it.
fn other_code(class: &str) -> bool {
    let named = class.contains('.') && !class.starts_with('[');
    named && compat_target(class) && !SHIPPED_PACKAGES.iter().any(|p| class.starts_with(p))
}

/// The package a class is listed under: its first three names.
fn package(class: &str) -> String {
    let names = class.split('.').take_while(|n| !n.starts_with(char::is_uppercase)).take(3);
    let package = names.collect::<Vec<_>>().join(".");
    if package.is_empty() { class.into() } else { package }
}

/// A mixin target outside the game: another mod's class (often an optional `@Pseudo` patch for when that
/// mod is installed, or a config library's screen), or one of the mod's own.
fn compat_target(class: &str) -> bool {
    !GAME_PACKAGES.iter().any(|p| class.starts_with(p))
}

/// What reading a jar's classes gathers.
#[derive(Default)]
struct Reading {
    classes: usize,
    mixins: usize,
    /// Whether a class does more than write to the log (see [`idle`]), or can't be read.
    works: bool,
    refs: BTreeSet<Ref>,
    /// The classes in the jars read, by their files' names.
    own: BTreeSet<String>,
    /// The classes used that are neither in [`MAPPED_PACKAGES`] nor in `own` so far (see [`other_code`]).
    others: BTreeSet<String>,
    links: reach::Links,
    /// Whether the jar says it is for NeoForge or Forge, and whether a class was found that they start.
    forge: bool,
    forge_starts: bool,
    /// Whether a jar in the mod's wasn't read, other than Fabric API: it can start classes of the mod.
    library: bool,
    mixin_uses: BTreeSet<(String, String)>,
    /// The classes with a name of one or two letters.
    short_names: usize,
    neoforge_dist: Option<Vec<String>>,
    /// The mods the bundled copies that were read require.
    requires: BTreeSet<String>,
    /// The ids of every bundled mod: needing one isn't needing another mod.
    ids: BTreeSet<String>,
    /// The licenses they state.
    licenses: Vec<meta::Stated>,
}

/// Whether using `r` does nothing in the game: what a mod's main class needs to be started, to write to the log
/// and to hold text.
fn idle(r: &Ref) -> bool {
    const LOG: &[&str] = &["org.slf4j.", "org.apache.logging.log4j."];
    const TYPES: &[&str] =
        &["net.neoforged.bus.api.IEventBus", "net.neoforged.fml.ModContainer", "net.neoforged.api.distmarker.Dist"];
    let member = r.member.as_deref();
    match r.class.as_str() {
        "java.lang.Object" | "java.lang.String" | "java.lang.StringBuilder" | "java.io.PrintStream" => true,
        "java.lang.invoke.StringConcatFactory" | "java.lang.invoke.MethodHandles" | "java.lang.invoke.MethodHandles$Lookup" => {
            true
        }
        "java.lang.System" => matches!(member, None | Some("out" | "err")),
        "java.lang.Class" => matches!(member, None | Some("getName" | "getSimpleName")),
        "net.neoforged.fml.common.Mod" => true,
        class if TYPES.contains(&class) => member.is_none(),
        class => class.starts_with("net.fabricmc.api.") || LOG.iter().any(|p| class.starts_with(p)),
    }
}

/// A name that Fabric mods had for one of Minecraft's classes up to 1.21.11: `net.minecraft.class_310`. Since
/// 26.1, Minecraft's own names are in its jar, and mods use those.
fn old_name(class: &str) -> bool {
    class.starts_with("net.minecraft.") && class.split(['.', '$']).any(|n| n.strip_prefix("class_").is_some_and(is_number))
}

/// Classes that had these names before 26.1 too, so they say nothing about the version.
const SAME_NAME: &[&str] =
    &["net.minecraft.server.MinecraftServer", "net.minecraft.server.Main", "net.minecraft.client.main.Main"];

fn is_number(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl Reading {
    /// Leaves out the names from before 26.1: in a jar for several versions, that code doesn't run on a newer one.
    /// When no newer name is used, the whole jar is for an older version: gives one of them.
    fn leave_out_old_names(&mut self) -> Option<String> {
        let used = self.refs.iter().map(|r| &r.class).chain(self.mixin_uses.iter().map(|(class, _)| class));
        let (old, new): (BTreeSet<&String>, BTreeSet<&String>) =
            used.filter(|c| c.starts_with("net.minecraft.") && !SAME_NAME.contains(&c.as_str())).partition(|c| old_name(c));
        if new.is_empty() {
            return old.first().map(|c| c.rsplit('.').next().unwrap_or(c).to_string());
        }
        self.refs.retain(|r| !old_name(&r.class));
        self.mixin_uses.retain(|(class, _)| !old_name(class));
        None
    }

    /// Notes the classes in a jar that is read as the mod, before they are read.
    fn owns<'a>(&mut self, files: impl Iterator<Item = &'a str>) {
        self.own.extend(files.filter_map(|f| f.strip_suffix(".class")).map(|f| f.replace('/', ".")));
    }

    /// Reads one class file of the mod.
    fn class(&mut self, data: &[u8], limits: &Limits) {
        let class = match classfile::parse(data, limits) {
            Ok(class) => class,
            Err(e) => {
                // A broken class is skipped; one past a limit would be missing from the report.
                if e.0 == classfile::TOO_DEEP {
                    limits.stop("its annotations nest too deeply");
                }
                self.works = true;
                return;
            }
        };
        self.classes += 1;
        self.works |= class.mixin.is_some() || !class.refs.iter().all(|r| self.own.contains(&r.class) || idle(r));
        self.short_names += usize::from(short(&class.name));
        self.forge_starts |= class.started;
        if let Some(dist) = &class.neoforge_mod {
            self.neoforge_dist.get_or_insert_with(|| dist.clone());
        }
        if let Some(m) = &class.mixin {
            self.mixins += 1;
            for t in &m.targets {
                // With no injectors, the target alone is listed.
                for method in m.methods.iter().map(String::as_str).chain(m.methods.is_empty().then_some("")) {
                    // Each pair takes time, so all are counted as names; only new ones go into the report.
                    if !limits.name(t) || !limits.name(method) {
                        return;
                    }
                    let used = (t.clone(), method.to_string());
                    if !self.mixin_uses.contains(&used) {
                        if !limits.report(t.len() + method.len()) {
                            return;
                        }
                        self.mixin_uses.insert(used);
                    }
                }
            }
        }
        // A mixin into another mod is only there for when that mod is too, and so is what it uses of it.
        let patch = class.mixin.as_ref().is_some_and(|m| !m.targets.is_empty() && m.targets.iter().all(|t| compat_target(t)));
        self.follow(&class, patch, limits);
        for r in class.refs {
            if !mapped(&r.class) {
                continue;
            }
            let length = r.class.len() + r.member.as_ref().map_or(0, String::len);
            if !self.refs.contains(&r) && limits.report(length) {
                self.refs.insert(r);
            }
        }
    }

    /// Notes the names a class uses that are the mod's own or other mods'. A bundled part can still turn
    /// out to have a class, so the rest are kept as names that may be the mod's.
    fn follow(&mut self, class: &classfile::ClassInfo, patch: bool, limits: &Limits) {
        let (mut uses, mut maybe) = (BTreeSet::new(), BTreeSet::new());
        for r in &class.refs {
            let name = r.class.as_str();
            if !self.own.contains(name) {
                if patch || mapped(name) || !other_code(name) {
                    if !["java.", "net.minecraft.", "com.mojang."].iter().any(|p| name.starts_with(p)) {
                        maybe.insert(name);
                    }
                    continue;
                }
                if !self.others.contains(name) {
                    if !limits.report(name.len()) {
                        return;
                    }
                    self.others.insert(name.into());
                }
            }
            uses.insert(name);
        }
        if reach::reads_annotations(class) {
            self.links.give_up();
        }
        // A class's name in a text can have slashes, and a key can too.
        let dotted: Vec<String> = class.texts.iter().filter(|t| t.contains('/')).map(|t| t.replace('/', ".")).collect();
        maybe.extend(class.texts.iter().chain(&dotted).chain(&class.annotated).map(String::as_str));
        if self.own.contains(&class.name) {
            self.links.class(&class.name, &uses, &maybe, class.started || reach::started_by_mixin(class));
            if class.plugin {
                self.links.plugin(&class.name);
            }
        } else {
            self.links.give_up();
        }
    }

    /// Reads a file in a jar that is read as the mod, when it names the classes of a service.
    fn service(&mut self, name: &str, file: impl Read, limits: &Limits) {
        if let Some(service) = name.strip_prefix(mod_page::SERVICES)
            && let Ok(list) = limits.unpack(file, MAX_FILE)
        {
            self.links.service(service, &String::from_utf8_lossy(&list));
        }
    }

    /// Notes what the metadata of a jar that is read as the mod starts. NeoForge and Forge start classes by
    /// their annotations instead (see [`classfile::ClassInfo::started`]).
    fn starts(&mut self, files: &meta::Files, zip: &mut zip::ZipArchive<impl Read + Seek>, limits: &Limits) {
        self.forge |= files.neoforge.is_some() || files.forge.is_some();
        let Some(json) = &files.fabric else { return };
        let starts = meta::starts(json);
        for (key, class) in &starts.entry_points {
            if reach::ENTRY_POINTS.contains(&key.as_str()) {
                self.links.start(class);
            } else {
                self.links.entry_point(key, class);
            }
        }
        starts.adapters.iter().for_each(|class| self.links.start(class));
        for config in &starts.configs {
            let Ok(file) = zip.by_name(config) else { continue };
            let text = limits.unpack(file, MAX_FILE).map(|b| String::from_utf8_lossy(&b).into_owned());
            match text.ok().and_then(|text| meta::mixin_plugin(&text).ok()) {
                Some(plugin) => plugin.iter().for_each(|class| self.links.start(class)),
                None => self.links.give_up(),
            }
        }
    }

    /// Reads a bundled jar's classes when `parts` says it is read as the mod. False when it isn't: a
    /// library, another mod, or a copy for another Minecraft.
    fn bundled(&mut self, name: &str, jar: &[u8], loader: meta::Loader, parts: &meta::Parts, limits: &Limits) -> bool {
        // Until it is known to be a part of the mod or Fabric API's.
        let library = std::mem::replace(&mut self.library, true);
        let Ok(mut zip) = limits.open(Cursor::new(jar)) else { return false };
        self.nested_ids(&mut zip, loader, limits, 2);
        let mut text = |file: &str| {
            let bytes = zip.by_name(file).ok().map(|f| limits.metadata(file, f))?;
            // `?` is neither JSON nor TOML, so a file that isn't text can't pass for one without a license.
            Some(bytes.ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or("?".into()))
        };
        let Some(main) = text(loader.metadata_file()) else { return false };
        self.ids.extend(meta::bundled_ids(loader, &main));
        let own = parts.read(name, &main);
        if own.is_some() || meta::fabric_api(&main) {
            self.library = library;
        }
        let Some(own) = own else { return false };
        // Read as the mod, so its licenses count as the mod's: those for other loaders too.
        let mut files = meta::Files::default();
        for file in ["fabric.mod.json", "META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
            if file != loader.metadata_file()
                && let Some(text) = text(file)
            {
                files.add(file, text);
            }
        }
        files.add(loader.metadata_file(), main);
        self.licenses.extend(files.licenses().into_iter().map(|s| meta::Stated { file: format!("{name}'s {}", s.file), ..s }));
        self.requires.extend(own.requires);
        self.starts(&files, &mut zip, limits);
        self.owns(zip.file_names());
        for i in 0..zip.len() {
            let Ok(file) = zip.by_index(i) else { continue };
            let name = file.name().to_string();
            if name.starts_with(mod_page::SERVICES) {
                self.service(&name, file, limits);
            } else if file.name().ends_with(".class")
                && !file.name().starts_with("META-INF/")
                && let Ok(data) = limits.unpack(file, MAX_FILE)
            {
                self.class(&data, limits);
            }
        }
        true
    }

    /// Reads the ids of the mods in the jars bundled in a bundled jar, which are `depth` deep.
    fn nested_ids(&mut self, zip: &mut zip::ZipArchive<impl Read + Seek>, loader: meta::Loader, limits: &Limits, depth: usize) {
        if depth > meta::MAX_BUNDLED {
            return;
        }
        for i in 0..zip.len() {
            let Ok(file) = zip.by_index(i) else { continue };
            if !loader.bundles(file.name()) {
                continue;
            }
            let Ok(jar) = limits.unpack(file, u64::MAX) else { continue };
            let Ok(mut inner) = limits.open(Cursor::new(&jar)) else { continue };
            self.nested_ids(&mut inner, loader, limits, depth + 1);
            let text = inner.by_name(loader.metadata_file()).ok().and_then(|f| limits.metadata(loader.metadata_file(), f).ok());
            if let Some(text) = text {
                self.ids.extend(meta::bundled_ids(loader, &String::from_utf8_lossy(&text)));
            }
        }
    }
}

fn unreadable(name: &str, e: std::io::Error) -> CheckError {
    CheckError(format!("{}: {e}", meta::one_line(name)))
}

pub fn scan(library: &Library, jar: &[u8]) -> Result<Scan, CheckError> {
    scan_within(library, jar, &Limits::default())
}

fn scan_within(library: &Library, jar: &[u8], limits: &Limits) -> Result<Scan, CheckError> {
    let mut zip = limits.open(Cursor::new(jar)).map_err(CheckError)?;
    let mut scan = Scan::default();
    let mut read = Reading::default();
    let mut files = meta::Files::default();
    let mut inner: Vec<(String, usize)> = Vec::new();
    let loader = meta::loader_in(&zip).unwrap_or_default();
    let own_code = mod_page::own_code(&zip);
    read.owns(zip.file_names());

    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(|e| CheckError(limits.check().err().unwrap_or(e.to_string())))?;
        let name = file.name().to_string();
        if meta::Files::wants(&name) {
            let bytes = limits.metadata(&name, file).map_err(|e| unreadable(&name, e))?;
            files.add(&name, String::from_utf8_lossy(&bytes).into_owned());
        } else if loader.bundles(&name) {
            let short = meta::one_line(name.rsplit('/').next().unwrap_or(&name));
            if file.size() > 0 {
                inner.push((short.clone(), i));
            } else {
                read.library = true;
            }
            if limits.report(short.len()) {
                scan.bundled.push(short);
            }
        } else if name.starts_with(mod_page::SERVICES) {
            read.service(&name, file, limits);
        } else if name.ends_with(".class") && !name.starts_with("META-INF/") {
            read.class(&limits.unpack(file, MAX_FILE).map_err(|e| unreadable(&name, e))?, limits);
        }
    }
    // The mod's code can be in the jars it bundles, all of it or a part.
    let parts = meta::Parts::of(loader, own_code, files.of(loader).unwrap_or_default());
    for (name, i) in inner {
        let file = zip.by_index(i).map_err(|e| CheckError(limits.check().err().unwrap_or(e.to_string())))?;
        let jar = limits.unpack(file, u64::MAX).map_err(|e| unreadable(&name, e))?;
        if read.bundled(&name, &jar, loader, &parts, limits) {
            scan.bundled_read.push(name);
            scan.bundled_at.push(i);
        }
    }
    read.starts(&files, &mut zip, limits);
    if read.forge && !read.forge_starts {
        read.links.give_up();
    }
    limits.check().map_err(CheckError)?;
    if let Some(name) = read.leave_out_old_names() {
        return Err(CheckError(format!(
            "This jar is for Minecraft 1.21.11 or older: its code uses names that newer versions no longer have ({name}). \
             Check the mod's file for Minecraft 26.1 or later."
        )));
    }
    let Reading {
        classes,
        mixins,
        works,
        refs,
        own,
        others,
        links,
        library: unread,
        forge: _,
        forge_starts: _,
        mixin_uses,
        short_names,
        neoforge_dist,
        mut requires,
        ids,
        licenses,
    } = read;
    let mut packages: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // A jar for both loaders is read as Fabric, but has its NeoForge code too.
    let neoforge = files.neoforge.is_some();
    let shipped = |c: &str| neoforge && NEOFORGE_SHIPPED.iter().any(|p| c.starts_with(p));
    for class in others.into_iter().filter(|c| !own.contains(c) && !shipped(c)) {
        packages.entry(package(&class)).or_default().push(class);
    }
    scan.classes = classes;
    scan.mixins = mixins;
    // What is in a jar inside this one isn't in the port.
    scan.only_files = !works && scan.bundled.is_empty() && zip.file_names().any(|f| original::folder(f).is_some());
    if scan.only_files {
        scan.other_files = original::for_others(zip.file_names());
    }

    let mut meta = meta::read(&files).map_err(CheckError)?;
    scan.stated_licenses = files.licenses();
    scan.stated_licenses.extend(licenses);
    if meta.loader == meta::Loader::NeoForge {
        meta.environment = neoforge_environment(neoforge_dist.as_deref().unwrap_or_default()).into();
    }
    scan.loader = meta.loader;
    scan.mod_id = meta.id;
    scan.name = meta.name;
    // When a part was read, the rest are its copies for other Minecraft versions or other mods.
    if own_code && scan.bundled_read.is_empty() {
        let maybe = |jar: &&String| meta::maybe_part_of(&scan.mod_id, &scan.name, jar);
        scan.bundled_maybe = scan.bundled.iter().filter(maybe).cloned().collect();
    }
    scan.version = meta.version;
    scan.environment = meta.environment;
    requires.extend(meta.requires);
    requires.retain(|id| *id != scan.mod_id && !ids.contains(id));
    scan.requires = requires
        .into_iter()
        .map(|id| RequiredMod { known: MAPPED_MODS.contains(&id.as_str()), id: meta::one_line(&id) })
        .collect();
    // A mod that can't run without another is made for it: none of that one's code is optional.
    let alone = scan.requires.iter().all(|r| r.known);
    let optional = alone && links.only_optional(packages.values().flatten(), &own, unread);
    let code = packages.into_iter().map(|(package, classes)| OtherCode { package, classes }).collect();
    if optional {
        scan.optional_code = code
    } else {
        scan.other_code = code
    }
    // Most of the mod's own classes named with one or two letters (`a`, `b`, `ab`): an obfuscator ran.
    scan.obfuscated = classes >= 10 && short_names * 2 > classes;

    // Code references: one row per entry; a class reference alone counts only when no member of it matched.
    let mut rows: BTreeMap<String, Mapped> = BTreeMap::new();
    let mut unknown: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let matched: BTreeSet<&str> = refs
        .iter()
        .filter(|r| r.member.is_some() && !library.find(&r.class, r.member.as_deref()).is_empty())
        .map(|r| r.class.as_str())
        .collect();
    for r in &refs {
        if r.member.is_none() && matched.contains(r.class.as_str()) {
            continue;
        }
        let found = library.find(&r.class, r.member.as_deref());
        if found.is_empty() {
            // The mod's own class: Cloth Config, YACL and Fabric API are mods too, and theirs have the names
            // the library maps.
            if own.contains(&r.class) {
                continue;
            }
            let members = unknown.entry(r.class.clone()).or_default();
            if let Some(m) = &r.member {
                members.insert(m.clone());
            }
            continue;
        }
        for e in found {
            rows.entry(e.id.clone()).or_insert_with(|| row(e, r, "call"));
        }
    }
    // A class named alone (only as a type) is unknown only when the library knows nothing about it:
    // no entry for the class, one of its members or a class nested in it. The modder ports the calls
    // made on it, and those are reported by member.
    let known = library.known_classes();
    unknown.retain(|class, members| !(members.is_empty() && known.contains(class.as_str())));

    for (class, method) in &mixin_uses {
        if compat_target(class) {
            scan.compat_mixins.push(if method.is_empty() { class.clone() } else { format!("{class}#{method}") });
            continue;
        }
        let member = (!method.is_empty()).then_some(method.as_str());
        let found = library.find(class, member);
        if found.is_empty() {
            scan.unknown_mixins.push(if method.is_empty() { class.clone() } else { format!("{class}#{method}") });
        }
        for e in found {
            let r = Ref { class: class.clone(), member: member.map(str::to_string) };
            rows.entry(e.id.clone()).or_insert_with(|| row(e, &r, "mixin"));
        }
    }

    scan.mapped = rows.into_values().collect();
    sort_rows(&mut scan.mapped);
    let mut unknown: Vec<Unknown> =
        unknown.into_iter().map(|(class, members)| Unknown { class, members: members.into_iter().collect() }).collect();
    unknown.sort_by(|a, b| b.members.len().cmp(&a.members.len()).then(a.class.cmp(&b.class)));
    scan.unknown = unknown;
    Ok(scan)
}

fn row(e: &library::Entry, r: &Ref, via: &'static str) -> Mapped {
    let fabric = match &r.member {
        Some(m) => format!("{}#{m}", r.class),
        None => r.class.clone(),
    };
    Mapped {
        entry: e.id.clone(),
        fabric,
        horizon: e.target(),
        status: e.info.status,
        minor: e.info.minor,
        notes: e.info.notes.clone(),
        via,
        seen_in: e.info.seen_in.clone(),
    }
}

/// `@Mod(dist = ...)` as an environment: `client` or `server` when it names one side only.
pub(crate) fn neoforge_environment(dist: &[String]) -> &'static str {
    match dist {
        [d] if d == "CLIENT" => "client",
        [d] if d == "DEDICATED_SERVER" => "server",
        _ => "*",
    }
}

/// Whether a class has a name of one or two letters.
fn short(class: &str) -> bool {
    let simple = class.rsplit('.').next().unwrap_or(class);
    simple.split('$').next().unwrap_or(simple).len() <= 2
}

/// `1 mixin`, `2 mixins`.
pub fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The verdict and summary for a scan, with its mappings on `game`.
fn judge(scan: &Scan, mapped: &[Mapped], game: Target) -> (Overall, String) {
    if scan.obfuscated {
        return (
            Overall::CantPort,
            "Most of this mod's classes have one- or two-letter names: it is obfuscated, so Hopper doesn't port it.".into(),
        );
    }
    let count = |s: Status| mapped.iter().filter(|m| m.status == s).count();
    let (direct, partial, missing) = (count(Status::Direct), count(Status::Partial), count(Status::Missing));
    let unknown = scan.unknown.len() + scan.unknown_mixins.len();
    let minor = mapped.iter().filter(|m| m.status == Status::Missing && m.minor).count();
    let known = direct + partial;
    let total = known + missing + unknown;
    let mut summary = format!(
        "{direct} direct, {partial} partial and {missing} missing mappings; {} and {} the library doesn't know yet.",
        counted(scan.unknown.len(), "class", "classes"),
        counted(scan.unknown_mixins.len(), "mixin target", "mixin targets")
    );
    if !scan.compat_mixins.is_empty() {
        summary += &match scan.compat_mixins.len() {
            1 => " 1 mixin patches another mod (for when it is installed too); it isn't counted.".to_string(),
            n => format!(" {n} mixins patch other mods (for when those are installed too); they aren't counted."),
        };
    }
    let verdict = if scan.only_files {
        let others: Vec<&str> = scan.requires.iter().filter(|r| !r.known).map(|r| r.id.as_str()).collect();
        if !scan.other_files.is_empty() {
            let kinds: BTreeSet<&str> = scan.other_files.iter().filter_map(|f| f.rsplit('/').next()).collect();
            summary = format!(
                "This mod is only files, but some are for another mod: the game itself doesn't read the folders named {}.",
                kinds.into_iter().take(5).collect::<Vec<_>>().join(", ")
            );
            Overall::Partial
        } else if others.is_empty() {
            summary = format!(
                "This mod is only files, such as textures, recipes or translations, and {} reads those as they are: \
                 Hopper's port has all of it. Test it in the game.",
                game.name()
            );
            Overall::FullyPortable
        } else {
            summary = format!(
                "This mod is only files, but they are for another mod ({}), which Hopper doesn't check.",
                others.join(", ")
            );
            Overall::Partial
        }
    } else if total == 0 {
        summary = "This mod uses nothing Hopper maps: it may not need Minecraft at all, or it only bundles other mods.".into();
        Overall::NeedsAPerson
    } else if missing > minor {
        summary += &format!(" Something it does has no {} API yet.", game.name());
        Overall::NeedsAPerson
    } else if known * 10 >= total * 9 && minor == 0 {
        if scan.requires.iter().any(|r| !r.known) {
            summary += " It can't run without another mod Hopper doesn't check, so it isn't easy.";
            Overall::Partial
        } else if !scan.other_code.is_empty() {
            let names: Vec<&str> = scan.other_code.iter().take(3).map(|o| o.package.as_str()).collect();
            let more = if scan.other_code.len() > names.len() { " and more" } else { "" };
            summary += &format!(
                " It uses code Hopper didn't read, from another mod or a jar inside this one ({}{more}), so it isn't easy.",
                names.join(", ")
            );
            Overall::Partial
        } else {
            Overall::Easy
        }
    } else if known * 10 >= total * 6 {
        Overall::Partial
    } else {
        Overall::NeedsAPerson
    };
    if minor > 0 && missing == minor {
        summary += &format!(" What has no {} API yet is small: a port can leave it out.", game.name());
    }
    (verdict, summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixins_into_other_mods_are_compatibility() {
        assert!(compat_target("com.terraformersmc.modmenu.event.ModMenuEventHandler"));
        assert!(compat_target("net.caffeinemc.mods.sodium.client.gui.SodiumOptionsGUI"));
        assert!(compat_target("me.fallenbreath.fastipping.utils.DummyClass"));
        assert!(!compat_target("net.minecraft.client.gui.Hud"));
        assert!(!compat_target("com.mojang.blaze3d.systems.RenderSystem"));
        assert!(!compat_target("org.lwjgl.glfw.GLFW"));
        assert!(!compat_target("java.lang.Thread"));
    }

    #[test]
    fn only_a_minor_missing_api_can_be_partial() {
        let mapped = |status, minor| Mapped {
            entry: String::new(),
            fabric: String::new(),
            horizon: String::new(),
            status,
            minor,
            notes: String::new(),
            via: "call",
            seen_in: vec![],
        };
        let verdict = |known: usize, missing: &[bool], unknown: usize| {
            let mut scan = Scan::default();
            scan.mapped.extend((0..known).map(|_| mapped(Status::Direct, false)));
            scan.mapped.extend(missing.iter().map(|&minor| mapped(Status::Missing, minor)));
            scan.unknown.extend((0..unknown).map(|_| Unknown { class: String::new(), members: vec![] }));
            judge(&scan, &scan.mapped, Target::Horizon).0
        };
        assert_eq!(verdict(99, &[], 1), Overall::Easy);
        // Something is still missing: partial at best, even when all the rest is known.
        assert_eq!(verdict(99, &[true], 0), Overall::Partial);
        assert_eq!(verdict(99, &[false], 0), Overall::NeedsAPerson);
        assert_eq!(verdict(99, &[true, false], 0), Overall::NeedsAPerson);
        // Too little known is still too little.
        assert_eq!(verdict(5, &[true], 5), Overall::NeedsAPerson);
    }

    #[test]
    fn a_report_has_sunrises_own_answers() {
        let entry = |member: &str, rest: &str| {
            let mut e: library::Entry = toml::from_str(&format!(
                "[from]\nloader = \"fabric\"\nclass = \"net.minecraft.client.Minecraft\"\nmember = \"{member}\"\n\n{rest}"
            ))
            .unwrap();
            e.id = member.into();
            e
        };
        let info = |status: &str| format!("[info]\nstatus = \"{status}\"\nnotes = \"Horizon does it.\"\nsince_api = \"0.2\"\n");
        let library = Library::new(vec![
            entry("same", &format!("[to]\nhost = \"host.same\"\n\n{}", info("direct"))),
            entry(
                "toast",
                &format!(
                    "[to]\nmissing = \"unrequested\"\n\n{}\n[sunrise]\nhost = \"host.add_toast\"\nstatus = \"direct\"\nnotes = \"Its own.\"\n",
                    info("missing")
                ),
            ),
        ]);
        let jar = jar(&[
            ("fabric.mod.json", mod_json("demo", None)),
            ("demo/A.class", class("demo/A", "same")),
            ("demo/B.class", class("demo/B", "toast")),
        ]);
        let report = || check(&library, "MIT", Some(&jar)).unwrap();
        let r = report();
        assert_eq!(r.verdict, Overall::NeedsAPerson);
        assert!(r.summary.contains("no Horizon API yet"));
        let on = r.sunrise.as_ref().unwrap();
        assert_eq!(on.verdict, Overall::Easy);
        let rows: Vec<(&str, &str)> = on.mapped.iter().map(|m| (m.horizon.as_str(), m.notes.as_str())).collect();
        assert_eq!(rows, [("host.same", "Sunrise does it."), ("host.add_toast", "Its own.")]);

        // For one game, its answers take the main place and the other's are gone.
        let sunrise = report().for_game(Target::Sunrise);
        assert_eq!((sunrise.verdict, sunrise.sunrise.is_none()), (Overall::Easy, true));
        assert_eq!(sunrise.scan.unwrap().mapped.len(), 2);
        let horizon = report().for_game(Target::Horizon);
        assert_eq!((horizon.verdict, horizon.sunrise.is_none()), (Overall::NeedsAPerson, true));
        // A license that stops the check says the same for both.
        let stopped = check(&library, "ARR", None).unwrap();
        assert!(stopped.sunrise.is_none());
        assert_eq!(stopped.for_game(Target::Sunrise).verdict, Overall::CantPort);
    }

    #[test]
    fn what_sunrise_lacks_does_not_show_horizons_name() {
        let entry = |to: &str, status: &str, sunrise: &str| -> library::Entry {
            toml::from_str(&format!(
                "[from]\nloader = \"fabric\"\nclass = \"net.minecraft.client.Minecraft\"\n\n[to]\n{to}\n\n\
                 [info]\nstatus = \"{status}\"\nnotes = \"A note.\"\nsince_api = \"0.2\"\n{sunrise}"
            ))
            .unwrap()
        };
        // Only Horizon has it.
        let e = entry("hook = \"some_hook\"", "partial", "\n[sunrise]\nstatus = \"missing\"\nnotes = \"Not here.\"\n");
        assert_eq!(e.on(Target::Horizon).shown, "hook some_hook");
        let on = e.on(Target::Sunrise);
        assert_eq!((on.hook, on.host, on.shown.as_str(), on.notes), (None, None, "no Sunrise API yet", "Not here."));
        // Neither has it, and Horizon was asked for it.
        let e = entry("missing = \"https://example.com/issues/1\"", "missing", "");
        assert_eq!(e.on(Target::Horizon).shown, "no Horizon API yet (https://example.com/issues/1)");
        assert_eq!(e.on(Target::Sunrise).shown, "no Sunrise API yet");
        // A table with only notes keeps the mapping.
        let e = entry("hook = \"some_hook\"", "partial", "\n[sunrise]\nnotes = \"Differs.\"\n");
        assert_eq!(e.on(Target::Sunrise).hook, Some("some_hook"));
    }

    /// A class `name` that calls `net.minecraft.client.Minecraft.<member>()`.
    fn class(name: &str, member: &str) -> Vec<u8> {
        class_calling(name, "net/minecraft/client/Minecraft", member)
    }

    /// A class `name` that calls `<owner>.<member>()`.
    fn class_calling(name: &str, owner: &str, member: &str) -> Vec<u8> {
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 9];
        c.extend(utf8(name));
        c.extend([7, 0, 1]);
        c.extend(utf8(owner));
        c.extend([7, 0, 3]);
        c.extend(utf8(member));
        c.extend(utf8("()V"));
        c.extend([12, 0, 5, 0, 6, 10, 0, 4, 0, 7]);
        // Access, this, super, then no interfaces, fields, methods or attributes.
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        c
    }

    fn jar(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            out.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut out, bytes).unwrap();
        }
        out.finish().unwrap().into_inner()
    }

    fn mod_json(id: &str, minecraft: Option<&str>) -> Vec<u8> {
        let depends = minecraft.map(|m| format!(r#","depends":{{"minecraft":"{m}"}}"#)).unwrap_or_default();
        format!(r#"{{"id":"{id}","version":"1.0"{depends}}}"#).into_bytes()
    }

    fn requiring(id: &str, mods: &[&str]) -> Vec<u8> {
        let depends: Vec<String> = mods.iter().map(|m| format!(r#""{m}":"*""#)).collect();
        format!(r#"{{"id":"{id}","version":"1.0","depends":{{{}}}}}"#, depends.join(",")).into_bytes()
    }

    /// A jar of a mod `id` with one class, and `more`.
    fn small_mod(id: &str, more: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        jar(&[vec![("fabric.mod.json", mod_json(id, None)), ("demo/Main.class", class("demo/Main", "getInstance"))], more]
            .concat())
    }

    #[test]
    fn a_mod_that_is_only_files_is_fully_portable() {
        let texture = ("assets/demo/textures/block/a.png", vec![0]);
        let verdict = |entries: &[(&str, Vec<u8>)]| {
            let whole = jar(entries);
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| {
                let s = scan(&Library::default(), jar).unwrap();
                (s.only_files, judge(&s, &s.mapped, Target::Horizon).0)
            });
            assert_eq!(a, b);
            a
        };
        let json = || ("fabric.mod.json", mod_json("demo", None));
        let main = |owner: &str, member: &str| ("demo/Main.class", class_calling("demo/Main", owner, member));
        assert_eq!(verdict(&[json(), texture.clone()]), (true, Overall::FullyPortable));
        // A main class that only writes to the log.
        assert_eq!(verdict(&[json(), texture.clone(), main("org/slf4j/Logger", "info")]), (true, Overall::FullyPortable));
        // Code that does something: its own files don't make up for that.
        for owner in ["net/minecraft/client/Minecraft", "java/nio/file/Files", "other/Library"] {
            let (files, verdict) = verdict(&[json(), texture.clone(), main(owner, "write")]);
            assert!(!files && verdict != Overall::FullyPortable, "{owner}");
        }
        let mixes = verdict(&[json(), texture.clone(), ("demo/Mixin.class", mixin(1, 0, 0))]);
        assert!(!mixes.0 && mixes.1 != Overall::FullyPortable);
        // Neither files nor code.
        assert_eq!(verdict(&[json()]), (false, Overall::NeedsAPerson));
        // Files for another mod.
        let needs = ("fabric.mod.json", requiring("demo", &["minecraft", "other"]));
        assert_eq!(verdict(&[needs, texture.clone()]), (true, Overall::Partial));
        let skills = ("data/demo/puffish_skills/a.json", b"{}".to_vec());
        assert_eq!(verdict(&[json(), texture, skills]), (true, Overall::Partial));
    }

    #[test]
    fn names_from_before_26_1_are_left_out_or_stop_the_check() {
        let calling = |owners: &[&str]| {
            let names: Vec<String> = (0..owners.len()).map(|i| format!("demo/A{i}")).collect();
            let files: Vec<String> = names.iter().map(|n| format!("{n}.class")).collect();
            let mut entries = vec![("fabric.mod.json", mod_json("demo", None))];
            entries.extend((0..owners.len()).map(|i| (files[i].as_str(), class_calling(&names[i], owners[i], "tick"))));
            scan(&Library::default(), &jar(&entries))
        };
        let unknown =
            |owners: &[&str]| -> Vec<String> { calling(owners).unwrap().unknown.into_iter().map(|u| u.class).collect() };
        let (new, old, inner) =
            ("net/minecraft/client/Minecraft", "net/minecraft/class_310", "net/minecraft/class_304$class_11900");
        // A jar for several versions: only the code for the newest counts.
        assert_eq!(unknown(&[new, old]), ["net.minecraft.client.Minecraft"]);
        // Also when most of its code is for older ones.
        assert_eq!(unknown(&[new, old, inner]), ["net.minecraft.client.Minecraft"]);
        let error = calling(&[old, inner]).unwrap_err().0;
        assert!(error.contains("1.21.11 or older") && error.contains("(class_304$class_11900)"), "{error}");
        // These classes have always had their names.
        assert!(calling(&["net/minecraft/server/MinecraftServer", "net/minecraft/server/Main", old]).is_err());
        // Another mod's name that only looks alike, and Minecraft's own.
        assert_eq!(unknown(&["net/minecraft/class_x"]), ["net.minecraft.class_x"]);
        assert_eq!(unknown(&["demo/class_1/Api", new]), ["net.minecraft.client.Minecraft"]);
    }

    #[test]
    fn a_jar_over_a_limit_has_no_report() {
        // With a file after the class: the error says what is too much, not that the next file can't be read.
        let demo = small_mod("demo", vec![("demo/Other.class", class("demo/Other", "getInstance"))]);
        let bundle = jar(&[("fabric.mod.json", mod_json("bundle", None)), ("META-INF/jars/demo.jar", demo.clone())]);
        let with = |jar: &[u8], set: &dyn Fn(&Limits)| {
            let limits = Limits::default();
            set(&limits);
            scan_within(&Library::default(), jar, &limits).map(|s| s.classes).map_err(|e| e.0)
        };
        for jar in [&demo, &bundle] {
            assert_eq!(with(jar, &|_| ()), Ok(2));
            type Set<'a> = &'a dyn Fn(&Limits);
            let over: [(Set, &str); 5] = [
                (&|l| l.list.set(100), "list of files"),
                (&|l| l.unpacked.set(150), "unpacks to too much"),
                (&|l| l.metadata.set(20), "too long together"),
                (&|l| l.names.set(100), "use too many names"),
                (&|l| l.report.set(50), "too many names for a report"),
            ];
            for (set, why) in over {
                let error = with(jar, set).unwrap_err();
                assert!(error.contains(why), "{error}");
            }
        }
        // Room for just what the outer jar takes of a list and a report: enough for it with an empty
        // bundled jar, so what stops the other one is in the bundled jar.
        let empty = jar(&[("fabric.mod.json", mod_json("bundle", None)), ("META-INF/jars/demo.jar", Vec::new())]);
        let listed = |jar: &[u8]| {
            let limits = Limits::default();
            limits.open(Cursor::new(jar)).unwrap();
            Limits::default().list.get() - limits.list.get()
        };
        let lists: &dyn Fn(&Limits) = &|l| l.list.set(listed(&bundle));
        let report: &dyn Fn(&Limits) = &|l| l.report.set("demo.jar".len() as u64 + 64);
        for (set, why) in [(lists, "list of files"), (report, "too many names for a report")] {
            assert!(with(&empty, set).is_ok());
            assert!(with(&bundle, set).unwrap_err().contains(why));
        }
        // The bundled jar's list and metadata count together with the outer jar's.
        let both = mod_json("bundle", None).len() + mod_json("demo", None).len();
        assert_eq!(with(&bundle, &|l| l.metadata.set(both as u64)), Ok(2));
        assert!(with(&bundle, &|l| l.metadata.set(both as u64 - 1)).is_err());
    }

    #[test]
    fn metadata_nested_too_deeply_is_refused() {
        // The parser limits the parts of a key and the tables in a value apart, not the two together.
        let key = vec!["a"; 79].join(".");
        let mut value = "1".to_string();
        for _ in 0..79 {
            value = format!("{{{key}={value}}}");
        }
        let toml = format!("[[mods]]\nmodId=\"demo\"\n[x]\n{key}={value}\n").into_bytes();
        let demo = jar(&[("META-INF/neoforge.mods.toml", toml)]);
        let bundle =
            jar(&[("META-INF/neoforge.mods.toml", neoforge_toml("bundle", "")), ("META-INF/jarjar/demo.jar", demo.clone())]);
        for jar in [demo, bundle] {
            assert!(scan(&Library::default(), &jar).is_err_and(|e| e.0.contains("nests too deeply")));
        }
    }

    /// A mixin class of `targets` classes, with an injector naming `methods` and, when `depth` isn't 0, a
    /// value nested that deep.
    fn mixin(targets: u16, methods: u16, depth: usize) -> Vec<u8> {
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let number = |n: usize| (n as u16).to_be_bytes();
        let annotations = |ty: u16, key: u16, value: Vec<u8>| {
            let body = [&number(1)[..], &ty.to_be_bytes(), &number(1), &key.to_be_bytes(), &value].concat();
            [&number(3)[..], &(body.len() as u32).to_be_bytes(), &body].concat()
        };
        let list = |of: Vec<Vec<u8>>| [&b"["[..], &number(of.len()), &of.concat()].concat();
        // The constant of the `i`th method or, after them, target.
        let constant = |tag: u8, i: u16| [&[tag][..], &number(9 + usize::from(i))].concat();

        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
        c.extend(number(9 + usize::from(methods + targets)));
        c.extend(utf8("demo/Mixin"));
        c.extend([7, 0, 1]);
        for s in ["RuntimeInvisibleAnnotations", "Lorg/spongepowered/asm/mixin/Mixin;", "value", "()V", "Lx/Inject;", "method"] {
            c.extend(utf8(s));
        }
        (0..methods).for_each(|i| c.extend(utf8(&format!("m{i}"))));
        (0..targets).for_each(|i| c.extend(utf8(&format!("La/B{i};"))));
        // Access, this, super, no interfaces or fields, and one method with the injector.
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 5, 0, 6, 0, 1]);
        c.extend(annotations(7, 8, list((0..methods).map(|i| constant(b's', i)).collect())));
        let mut values: Vec<_> = (0..targets).map(|i| constant(b'c', methods + i)).collect();
        if depth > 0 {
            values.push([b"[\0\x01".repeat(depth), b"s\0\x05".to_vec()].concat());
        }
        c.extend(number(1));
        c.extend(annotations(4, 5, list(values)));
        c
    }

    #[test]
    fn a_mixin_named_twice_is_listed_once() {
        let demo = |classes: &[(&str, Vec<u8>)]| jar(&[&[("fabric.mod.json", mod_json("demo", None))], classes].concat());
        // Room in the report for the one use of the mixin, not for two.
        let twice = demo(&[("demo/A.class", mixin(1, 0, 0)), ("demo/B.class", mixin(1, 0, 0))]);
        let limits = Limits::default();
        limits.report.set(100);
        assert_eq!(scan_within(&Library::default(), &twice, &limits).map(|s| s.mixins).map_err(|e| e.0), Ok(2));

        // A small class can pair many targets with many methods, and the next one do it again: every pair
        // takes time, so each counts, new or not.
        let pairs = demo(&[("demo/A.class", mixin(100, 100, 0))]);
        let limits = Limits::default();
        assert!(scan_within(&Library::default(), &pairs, &limits).is_ok());
        assert!(Limits::default().names.get() - limits.names.get() > 1 << 20);
    }

    #[test]
    fn annotations_nested_too_deeply_are_refused() {
        let demo = |depth| small_mod("demo", vec![("demo/A.class", mixin(1, 1, depth))]);
        assert!(scan(&Library::default(), &demo(3)).is_ok());
        assert!(scan(&Library::default(), &demo(1000)).is_err_and(|e| e.0.contains("annotations nest too deeply")));
    }

    #[test]
    fn a_bundled_jar_counts_once() {
        // Bytes that don't pack, so both ways of storing the bundled jar take about its size.
        let mut seed = 1u32;
        let noise: Vec<u8> = std::iter::repeat_with(|| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        })
        .take(1 << 20)
        .collect();
        let demo = small_mod("demo", vec![("assets/noise.bin", noise)]);
        for method in [zip::CompressionMethod::Stored, zip::CompressionMethod::Deflated] {
            let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let options = zip::write::SimpleFileOptions::default().compression_method(method);
            for (name, bytes) in [("fabric.mod.json", mod_json("bundle", None)), ("META-INF/jars/demo.jar", demo.clone())] {
                out.start_file(name, options).unwrap();
                std::io::Write::write_all(&mut out, &bytes).unwrap();
            }
            let bundle = out.finish().unwrap().into_inner();
            let room = || {
                let limits = Limits::default();
                limits.unpacked.set(bundle.len() as u64 * 3 / 2);
                limits
            };
            assert_eq!(scan_within(&Library::default(), &bundle, &room()).map(|s| s.classes).map_err(|e| e.0), Ok(1));
            assert!(mod_page::slim_within(Cursor::new(&bundle), &room()).is_ok());
        }
    }

    #[test]
    fn only_the_top_of_a_manifest_is_read() {
        let manifest = [b"Implementation-Version: 1.2\n".to_vec(), vec![b'x'; 1 << 20]].concat();
        let toml = neoforge_toml("demo", "").iter().map(|&b| b as char).collect::<String>().replace("1.0", "${file.jarVersion}");
        let jar = jar(&[("META-INF/neoforge.mods.toml", toml.into_bytes()), ("META-INF/MANIFEST.MF", manifest)]);
        assert_eq!(scan(&Library::default(), &jar).unwrap().version, "1.2");
    }

    #[test]
    fn names_in_a_jar_stay_on_one_line() {
        let code = class("demo/Main", "get\npub fn x() {}");
        let entries = [
            ("fabric.mod.json", requiring("demo", &[r"other\nmod"])),
            ("META-INF/jars/a\nb.jar", vec![]),
            ("demo/Main.class", code),
        ];
        let found = scan(&Library::default(), &jar(&entries)).unwrap();
        assert_eq!(found.unknown[0].members, ["get pub fn x() {}"]);
        assert_eq!((found.requires[0].id.as_str(), found.bundled[0].as_str()), ("other mod", "a b.jar"));
    }

    #[test]
    fn a_title_from_modrinth_stays_on_one_line() {
        let page = serde_json::json!({ "project_type": "mod", "title": "Toy\npub fn x() {}" });
        assert_eq!(mod_page::read_project(&page, "toy").unwrap().title, "Toy pub fn x() {}");
    }

    #[test]
    fn lists_the_mods_a_mod_requires() {
        let code = || ("demo/Main.class", class("demo/Main", "getInstance"));
        let with = jar(&[("fabric.mod.json", requiring("demo", &["minecraft", "geckolib", "cloth-config"])), code()]);
        let without = jar(&[("fabric.mod.json", requiring("demo", &["minecraft"])), code()]);
        let read = |jar: &[u8]| scan(&Library::default(), &mod_page::slim(Cursor::new(jar)).unwrap()).unwrap();
        let (with, without) = (read(&with), read(&without));
        let found: Vec<(&str, bool)> = with.requires.iter().map(|r| (r.id.as_str(), r.known)).collect();
        assert_eq!(found, [("cloth-config", true), ("geckolib", false)]);
        assert!(without.requires.is_empty());
    }

    #[test]
    fn a_mod_in_the_jar_is_not_required() {
        let library = |id: &str, provides: &str, more: Vec<(&str, Vec<u8>)>| {
            let json = format!(r#"{{"id":"{id}","provides":[{provides}]}}"#).into_bytes();
            jar(&[vec![("fabric.mod.json", json), ("l/L.class", class("l/L", "getWindow"))], more].concat())
        };
        let deep = library("deep", "", vec![]);
        let gui = library("gui", r#""old-gui","older-gui""#, vec![("META-INF/jars/deep.jar", deep)]);
        let mods = ["gui", "older-gui", "deep", "geckolib"];
        let fabric = jar(&[
            ("fabric.mod.json", requiring("demo", &mods)),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jars/gui.jar", gui.clone()),
            ("META-INF/jars/broken.jar", b"broken".to_vec()),
        ]);
        // The same next to a part of the mod, and in it.
        let part = |more| {
            jar(&[vec![("fabric.mod.json", requiring("demo-client", &mods)), ("p/P.class", class("p/P", "clientName"))], more]
                .concat())
        };
        let next_to = jar(&[
            ("fabric.mod.json", mod_json("demo", None)),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jars/client.jar", part(vec![])),
            ("META-INF/jars/gui.jar", gui.clone()),
        ]);
        let inside = jar(&[
            ("fabric.mod.json", mod_json("demo", None)),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jars/client.jar", part(vec![("META-INF/jars/gui.jar", gui)])),
        ]);
        // A NeoForge jar can have more than one mod.
        let two = [neoforge_toml("gui", ""), b"[[mods]]\nmodId = \"older-gui\"\n".to_vec()].concat();
        let two =
            jar(&[("META-INF/neoforge.mods.toml", two), ("META-INF/jarjar/deep.jar", neoforge_copy("deep", "[26,)", &[], &[]))]);
        let main = ("demo/Main.class", class("demo/Main", "getInstance"));
        let mut entries = vec![main, ("META-INF/jarjar/two.jar", two)];
        let depends: String = mods.iter().map(|m| format!("[[dependencies.demo]]\nmodId = \"{m}\"\n")).collect();
        entries.insert(0, ("META-INF/neoforge.mods.toml", neoforge_toml("demo", &depends)));
        for whole in [fabric, next_to, inside, jar(&entries)] {
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let again = mod_page::slim(Cursor::new(&slim)).unwrap();
            let read = |jar: &[u8]| scan(&Library::default(), jar).unwrap();
            let full = read(&whole);
            assert_eq!(full.requires, [RequiredMod { id: "geckolib".into(), known: false }]);
            assert!(!members(&full).contains(&"getWindow".to_string()));
            for small in [read(&slim), read(&again)] {
                assert_eq!((&small.requires, &small.bundled), (&full.requires, &full.bundled));
                assert_eq!((&small.bundled_read, members(&small)), (&full.bundled_read, members(&full)));
            }
        }
    }

    #[test]
    fn forge_config_api_port_is_known() {
        let library = library::whole();
        let registry = "fuzs/forgeconfigapiport/fabric/api/v6/ConfigRegistry";
        let found = scan(
            library,
            &jar(&[
                ("fabric.mod.json", requiring("demo", &["forgeconfigapiport", "puzzleslib"])),
                ("demo/Main.class", class_calling("demo/Main", registry, "register")),
            ]),
        )
        .unwrap();
        let known: Vec<(&str, bool)> = found.requires.iter().map(|r| (r.id.as_str(), r.known)).collect();
        assert_eq!(known, [("forgeconfigapiport", true), ("puzzleslib", false)]);
        assert_eq!(
            found.mapped.iter().map(|m| m.entry.as_str()).collect::<Vec<_>>(),
            ["config/forgeconfigapiport-config-registry"]
        );
        assert!(found.unknown.is_empty());
    }

    #[test]
    fn a_settings_librarys_own_classes_are_its_own() {
        let popup = class_calling("demo/Main", "dev/isxander/yacl3/demo/Popup", "open");
        let unknown = |more: Vec<(&str, Vec<u8>)>| {
            let files = [vec![("fabric.mod.json", mod_json("demo", None)), ("demo/Main.class", popup.clone())], more].concat();
            scan(&Library::default(), &jar(&files)).unwrap().unknown.iter().map(|u| u.class.clone()).collect::<Vec<_>>()
        };
        // Another mod uses YACL's class; YACL itself has it.
        assert_eq!(unknown(vec![]), ["dev.isxander.yacl3.demo.Popup"]);
        let own = class_calling("dev/isxander/yacl3/demo/Popup", "dev/isxander/yacl3/demo/Popup", "open");
        assert!(unknown(vec![("dev/isxander/yacl3/demo/Popup.class", own)]).is_empty());
    }

    #[test]
    fn a_mod_that_requires_an_unknown_mod_is_not_easy() {
        let row = |status| Mapped {
            entry: String::new(),
            fabric: String::new(),
            horizon: String::new(),
            status,
            minor: false,
            notes: String::new(),
            via: "call",
            seen_in: vec![],
        };
        let judged = |partial: usize, missing: usize, unknown: usize, requires: &[(&str, bool)]| {
            let mut scan = Scan::default();
            scan.mapped.extend((0..partial).map(|_| row(Status::Partial)));
            scan.mapped.extend((0..missing).map(|_| row(Status::Missing)));
            scan.unknown.extend((0..unknown).map(|_| Unknown { class: String::new(), members: vec![] }));
            scan.requires.extend(requires.iter().map(|&(id, known)| RequiredMod { id: id.into(), known }));
            let [horizon, sunrise] = Target::ALL.map(|t| judge(&scan, &scan.mapped, t));
            assert_eq!(horizon.0, sunrise.0);
            horizon
        };
        let (known, other) = (("cloth-config", true), ("geckolib", false));
        assert_eq!(judged(9, 0, 1, &[]).0, Overall::Easy);
        assert_eq!(judged(9, 0, 1, &[known]).0, Overall::Easy);
        let (verdict, summary) = judged(9, 0, 1, &[known, other]);
        assert_eq!(verdict, Overall::Partial);
        assert!(summary.ends_with("It can't run without another mod Hopper doesn't check, so it isn't easy."), "{summary}");
        // The other verdicts stay as they are.
        for (partial, missing, unknown) in [(7, 0, 3), (3, 0, 7), (9, 1, 0), (0, 0, 0)] {
            assert_eq!(judged(partial, missing, unknown, &[other]), judged(partial, missing, unknown, &[]));
        }
    }

    #[test]
    fn a_mod_that_uses_code_hopper_did_not_read_is_not_easy() {
        let uses = |owner: &str| {
            let more = vec![("demo/Page.class", class_calling("demo/Page", owner, "open"))];
            let whole = small_mod("demo", more);
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| scan(&Library::default(), jar).unwrap().other_code);
            assert_eq!(a, b);
            a
        };
        let sodium = "net/caffeinemc/mods/sodium/api/Options";
        let found = uses(sodium);
        assert_eq!(found, [OtherCode { package: "net.caffeinemc.mods".into(), classes: vec![sodium.replace('/', ".")] }]);
        // The mod's own, the game's, its libraries', the loaders' and a mod the library maps.
        for known in [
            "demo/Main",
            "net/minecraft/client/Minecraft",
            "org/slf4j/Logger",
            "org/joml/Matrix4f",
            "org/spongepowered/include/com/google/common/collect/ImmutableList",
            "com/azure/json/JsonReader",
            "ca/weblite/objc/Client",
            "net/minecraftforge/fml/ModList",
            "java/util/List",
            "kotlin/Unit",
            "com/terraformersmc/modmenu/api/ModMenuApi",
            "me/shedaniel/math/Point",
            "[Ldemo/Main;",
        ] {
            assert_eq!(uses(known), [], "{known}");
        }

        let mut scan = Scan::default();
        let row = |status| Mapped {
            entry: String::new(),
            fabric: String::new(),
            horizon: String::new(),
            status,
            minor: false,
            notes: String::new(),
            via: "call",
            seen_in: vec![],
        };
        scan.mapped.extend((0..9).map(|_| row(Status::Direct)));
        assert_eq!(judge(&scan, &scan.mapped, Target::Horizon).0, Overall::Easy);
        scan.other_code = found;
        let (verdict, summary) = judge(&scan, &scan.mapped, Target::Horizon);
        assert_eq!(verdict, Overall::Partial);
        assert!(summary.contains("(net.caffeinemc.mods)"), "{summary}");
    }

    #[test]
    fn code_in_a_bundled_jar_counts_as_the_mods_only_when_it_is_read() {
        let own = part(Some(mod_json("demo-core", None)), "x");
        let calls = |owner: &str| class_calling("demo/Page", owner, "open");
        let found = |inner: Vec<u8>, name: &str, owner: &str| {
            let jar = small_mod("demo", vec![("demo/Page.class", calls(owner)), (name, inner)]);
            let scan = scan(&Library::default(), &jar).unwrap();
            (scan.bundled_read.len(), scan.other_code.iter().map(|o| o.package.clone()).collect::<Vec<_>>())
        };
        // A library's jar isn't read, so what the mod uses of it is code Hopper didn't read.
        let library = jar(&[("org/yaml/snakeyaml/Yaml.class", class("org/yaml/snakeyaml/Yaml", "x"))]);
        let expected = (0, vec!["org.yaml.snakeyaml".to_string()]);
        assert_eq!(found(library, "META-INF/jars/snakeyaml.jar", "org/yaml/snakeyaml/Yaml"), expected);
        let (read, other) = found(own, "META-INF/jars/demo-core.jar", "p/Part");
        assert_eq!((read, other.is_empty()), (1, true), "{other:?}");
    }

    #[test]
    fn code_the_mod_never_starts_is_optional() {
        let sodium = "net/caffeinemc/mods/sodium/api/Options";
        let calls = |name: &str, owner: &str| (format!("{name}.class"), class_calling(name, owner, "x"));
        let json = |entries: &str| format!(r#"{{"id":"demo","version":"1.0","entrypoints":{{{entries}}}}}"#).into_bytes();
        let main = r#""main":["demo.Main"]"#;
        // Main leads to A, B and C; Page, which uses Sodium, is only named by `more`.
        let chain = vec![
            calls("demo/Main", "demo/A"),
            calls("demo/A", "demo/B"),
            calls("demo/B", "demo/C"),
            calls("demo/C", "java/util/List"),
        ];
        let read = |metadata: Vec<u8>, more: Vec<(String, Vec<u8>)>| {
            let files: Vec<_> = [vec![("fabric.mod.json".to_string(), metadata)], more].concat();
            let whole = jar(&files.iter().map(|(n, b)| (n.as_str(), b.clone())).collect::<Vec<_>>());
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| {
                let s = scan(&Library::default(), jar).unwrap();
                (s.other_code, s.optional_code)
            });
            assert_eq!(a, b);
            assert!(a.0.is_empty() != a.1.is_empty(), "{a:?}");
            !a.1.is_empty()
        };
        let with = |more: Vec<(String, Vec<u8>)>| [chain.clone(), vec![calls("demo/Page", sodium)], more].concat();
        assert!(read(json(main), with(vec![])));
        // An entry point another mod calls, and one written as an object, with a member.
        assert!(read(
            json(r#""main":[{"adapter":"default","value":"demo.Main::init"}],"sodium:config":["demo.Page"]"#),
            with(vec![])
        ));
        for start in [r#""main":["demo.Main","demo.Page"]"#, r#""main":["demo.Main"],"modmenu":[{"value":"demo.Page::new"}]"#] {
            assert!(!read(json(start), with(vec![])), "{start}");
        }
        // Too little of the mod is led to: it's made for Sodium, or starts in a way Hopper doesn't see.
        assert!(!read(json(r#""sodium:config":["demo.Page"]"#), with(vec![])));
        let unseen = (0..3).map(|i| calls(&format!("demo/U{i}"), "java/util/List")).collect();
        assert!(!read(json(main), with(unseen)));
        // Much of the mod is for Sodium, but it is known that Sodium starts it.
        let side = || {
            let page = vec![calls("demo/Page", "demo/P"), calls("demo/P", "demo/Q"), calls("demo/Q", sodium)];
            [chain.clone(), page].concat()
        };
        assert!(!read(json(main), side()));
        assert!(read(json(&format!(r#"{main},"sodium:config":["demo.Page"]"#)), side()));
        // One of two classes that use it is led to.
        let mut led = with(vec![]);
        led[3] = calls("demo/C", sodium);
        assert!(!read(json(main), led));
        // Loaded by its name: as text, or as a service the mod loads.
        let mut by_name = with(vec![]);
        by_name[3].1 = class_with_text("demo/C", "demo.Page");
        assert!(!read(json(main), by_name));
        let service = |name: &str| (format!("META-INF/services/{name}"), b"# Ours\ndemo.Page # x\n".to_vec());
        assert!(!read(json(main), with(vec![service("demo.C")])));
        assert!(read(json(main), with(vec![service("net.other.Plugin")])));
        // A mixin starts what it leads to.
        let mut mixed = with(vec![]);
        mixed.push(("demo/Mixin.class".into(), mixin_naming("demo/Page")));
        assert!(!read(json(main), mixed));
        // In a jar for more loaders, each starts classes of its own. With none found, Hopper can't tell.
        let toml = ("META-INF/neoforge.mods.toml".to_string(), neoforge_toml("demo", ""));
        assert!(!read(json(main), with(vec![toml.clone()])));
        let forge = |leads_to: &str| {
            ("demo/NeoForge.class".to_string(), class_marked("demo/NeoForge", leads_to, "Lnet/neoforged/fml/common/Mod;"))
        };
        assert!(read(json(main), with(vec![toml.clone(), forge("demo/A")])));
        assert!(!read(json(main), with(vec![toml, forge("demo/Page")])));
        // A bundled part has entry points and services of its own.
        let part = |entries: &str| {
            let text = format!(r#"{{"id":"demo-core","version":"1.0","entrypoints":{{{entries}}}}}"#).into_bytes();
            let page = calls("core/Page", sodium);
            ("META-INF/jars/demo-core.jar".to_string(), jar(&[("fabric.mod.json", text), (&page.0, page.1.clone())]))
        };
        assert!(read(json(main), [chain.clone(), vec![part("")]].concat()));
        assert!(!read(json(main), [chain.clone(), vec![part(r#""client":["core.Page"]"#)]].concat()));
    }

    /// Whether `demo/Page.class`'s use of Sodium is optional in a Fabric jar with this metadata next to its
    /// id and these files. `demo.Main` leads to `demo.A`, and that one after the other to all but `demo.Page`, `demo.D` last.
    fn page_is_optional(metadata: &str, more: Vec<(&str, Vec<u8>)>) -> bool {
        let json = format!(r#"{{"id":"demo","version":"1.0",{metadata}}}"#).into_bytes();
        let calls = |name: &str, owner: &str| class_calling(name, owner, "x");
        let mut files = vec![
            ("fabric.mod.json", json),
            ("demo/Main.class", calls("demo/Main", "demo/A")),
            ("demo/A.class", calls("demo/A", "demo/B")),
            ("demo/B.class", calls("demo/B", "demo/C")),
            ("demo/C.class", calls("demo/C", "demo/E")),
            ("demo/E.class", calls("demo/E", "demo/F")),
            ("demo/F.class", calls("demo/F", "demo/D")),
            ("demo/D.class", calls("demo/D", "java/util/List")),
            ("demo/Page.class", calls("demo/Page", "net/caffeinemc/mods/sodium/api/Options")),
        ];
        for (name, bytes) in more {
            files.retain(|(n, _)| *n != name);
            files.push((name, bytes));
        }
        let whole = jar(&files);
        let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
        let [a, b] = [&whole, &slim].map(|jar| {
            let s = scan(&Library::default(), jar).unwrap();
            (s.other_code, s.optional_code)
        });
        assert_eq!(a, b);
        assert!(a.0.is_empty() != a.1.is_empty(), "{a:?}");
        a.0.is_empty()
    }

    const MAIN: &str = r#""entrypoints":{"main":["demo.Main"]}"#;

    #[test]
    fn nothing_is_optional_in_a_mod_that_requires_another() {
        let with = |id: &str| page_is_optional(&format!(r#"{MAIN},"depends":{{"{id}":"*"}}"#), vec![]);
        assert!(!with("sodium"));
        assert!(with("cloth-config") && with("fabric-api"));
    }

    #[test]
    fn an_entry_point_the_mod_or_a_library_in_it_calls_is_started() {
        let main = r#""entrypoints":{"main":["demo.Main"],"demo:page":["demo.Page::new"]}"#;
        assert!(page_is_optional(main, vec![]));
        // The mod has the key itself, in a class that is led to or in one that isn't.
        let text = |name: &str| class_with_text(name, "demo:page");
        assert!(!page_is_optional(main, vec![("demo/D.class", text("demo/D"))]));
        assert!(page_is_optional(main, vec![("demo/Unused.class", text("demo/Unused"))]));
        // A library in the jar can call it, but Fabric API doesn't.
        let bundled = |json: &str| vec![("META-INF/jars/lib.jar", jar(&[("fabric.mod.json", json.as_bytes().to_vec())]))];
        let library = || bundled(r#"{"id":"some_lib","version":"1"}"#);
        assert!(!page_is_optional(main, library()));
        assert!(page_is_optional(MAIN, library()));
        assert!(!page_is_optional(main, vec![("META-INF/jars/plain.jar", jar(&[("x/X.class", class("x/X", "x"))]))]));
        let module = r#"{"id":"fabric-lifecycle-events-v1","custom":{"fabric-api:module-lifecycle":"stable"}}"#;
        assert!(page_is_optional(main, bundled(module)));
        // A key the mod starts itself says nothing about the library.
        let own = r#""entrypoints":{"main":["demo.Main"],"demo:page":["demo.B"]}"#;
        assert!(page_is_optional(own, [library(), vec![("demo/D.class", text("demo/D"))]].concat()));
    }

    #[test]
    fn the_plugin_of_a_mixin_config_is_started() {
        let config = |text: &str| vec![("demo.mixins.json", text.as_bytes().to_vec())];
        let plugin = || config(r#"{"required":true,"package":"demo","plugin":"demo.Page","mixins":["X"]}"#);
        assert!(!page_is_optional(&format!(r#"{MAIN},"mixins":["demo.mixins.json"]"#), plugin()));
        let object = r#""mixins":[{"config":"demo.mixins.json","environment":"client"}]"#;
        assert!(!page_is_optional(&format!("{MAIN},{object}"), plugin()));
        assert!(page_is_optional(&format!("{MAIN},{object}"), config(r#"{"package":"demo"}"#)));
        // One that can't be read can name a plugin.
        assert!(!page_is_optional(&format!("{MAIN},{object}"), config("{")));
        assert!(page_is_optional(MAIN, plugin()));
    }

    #[test]
    fn names_of_a_bundled_parts_classes_are_followed() {
        let part = |more: Vec<(&str, Vec<u8>)>| {
            let page = class_calling("core/Page", "net/caffeinemc/mods/sodium/api/Options", "x");
            let json = br#"{"id":"demo-core","version":"1.0"}"#.to_vec();
            let files = [vec![("fabric.mod.json", json), ("core/Page.class", page)], more].concat();
            ("META-INF/jars/demo-core.jar", jar(&files))
        };
        let page = || ("demo/Page.class", class_calling("demo/Page", "java/util/List", "x"));
        assert!(page_is_optional(MAIN, vec![page(), part(vec![])]));
        // As a text in the outer jar.
        for name in ["core.Page", "core/Page"] {
            let text = ("demo/D.class", class_with_text("demo/D", name));
            assert!(!page_is_optional(MAIN, vec![page(), text, part(vec![])]), "{name}");
        }
        // As a service whose interface is in the part and whose file is in the outer jar.
        let service = ("META-INF/services/core.Api", b"core.Page".to_vec());
        let loads = ("demo/D.class", class_calling("demo/D", "core/Api", "x"));
        let api = || part(vec![("core/Api.class", class_calling("core/Api", "java/util/List", "x"))]);
        assert!(!page_is_optional(MAIN, vec![page(), service.clone(), loads.clone(), api()]));
        assert!(page_is_optional(MAIN, vec![page(), loads, api()]));
    }

    #[test]
    fn language_adapters_and_classes_in_annotations_are_followed() {
        assert!(!page_is_optional(&format!(r#"{MAIN},"languageAdapters":{{"demo":"demo.Page"}}"#), vec![]));
        for (class, optional) in [("demo/Page", false), ("demo/B", true)] {
            for nested in [false, true] {
                let annotated = ("demo/D.class", class_annotated("demo/D", class, nested));
                assert_eq!(page_is_optional(MAIN, vec![annotated]), optional, "{class} {nested}");
            }
        }
    }

    /// A class `name` with the annotation `@A({class}.class)`, or `@A(@A({class}.class))`.
    fn class_annotated(name: &str, class: &str, nested: bool) -> Vec<u8> {
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 7];
        c.extend(utf8(name));
        c.extend([7, 0, 1]);
        for s in ["RuntimeVisibleAnnotations", "Lx/A;", "value", &format!("L{class};")] {
            c.extend(utf8(s));
        }
        // Those are the constants 3 to 6. The value names a class, or is an annotation that does.
        let value = [b'c', 0, 6];
        let one = |value: &[u8]| [&[0, 4, 0, 1, 0, 5][..], value].concat();
        let annotation = if nested { one(&[&b"@"[..], &one(&value)].concat()) } else { one(&value) };
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 3]);
        c.extend((annotation.len() as u32 + 2).to_be_bytes());
        c.extend([0, 1]);
        c.extend(annotation);
        c
    }

    #[test]
    fn what_a_neoforge_mod_never_starts_is_optional() {
        const MOD: &str = "Lnet/neoforged/fml/common/Mod;";
        let optional = |more: Vec<(&str, Vec<u8>)>| {
            let mut files = vec![
                ("META-INF/neoforge.mods.toml", neoforge_toml("demo", "")),
                ("demo/A.class", class_calling("demo/A", "demo/B", "x")),
                ("demo/B.class", class_calling("demo/B", "demo/C", "x")),
                ("demo/C.class", class_calling("demo/C", "java/util/List", "x")),
                ("demo/Page.class", class_marked("demo/Page", "mezz/jei/api/IModPlugin", "Lmezz/jei/api/JeiPlugin;")),
            ];
            files.retain(|(name, _)| more.iter().all(|(n, _)| n != name));
            files.extend(more);
            let whole = jar(&files);
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| {
                let s = scan(&Library::default(), jar).unwrap();
                (s.other_code, s.optional_code)
            });
            assert_eq!(a, b);
            assert!(a.0.is_empty() != a.1.is_empty(), "{a:?}");
            a.0.is_empty()
        };
        let main = |leads_to: &str| ("demo/Main.class", class_marked("demo/Main", leads_to, MOD));
        assert!(optional(vec![main("demo/A")]));
        assert!(!optional(vec![main("demo/Page")]));
        // Much of the mod is for JEI: enough of it is led to only when it is known that JEI starts the page.
        for (annotation, known) in [("Lmezz/jei/api/JeiPlugin;", true), ("Lx/A;", false)] {
            let page = ("demo/Page.class", class_marked("demo/Page", "demo/P", annotation));
            let p = ("demo/P.class", class_calling("demo/P", "demo/Q", "x"));
            let q = ("demo/Q.class", class_calling("demo/Q", "mezz/jei/api/IModPlugin", "x"));
            assert_eq!(optional(vec![main("demo/A"), page, p, q]), known, "{annotation}");
        }
        // Nothing NeoForge starts was found.
        assert!(!optional(vec![]));
        // An event listener is started too, whoever names it.
        for listener in
            ["Lnet/neoforged/fml/common/EventBusSubscriber;", "Lnet/minecraftforge/fml/common/Mod$EventBusSubscriber;"]
        {
            let class = ("demo/Listener.class", class_marked("demo/Listener", "demo/Page", listener));
            assert!(!optional(vec![main("demo/A"), class]), "{listener}");
        }
        // One of the mod's own annotations can start the page, and so can a service the loader loads.
        let scanner = class_calling("demo/C", "net/neoforged/neoforgespi/language/ModFileScanData", "x");
        assert!(!optional(vec![main("demo/A"), ("demo/C.class", scanner)]));
        let service = |name: &'static str| (name, b"demo.Page".to_vec());
        assert!(!optional(vec![main("demo/A"), service("META-INF/services/net.neoforged.neoforgespi.locating.IModFileReader")]));
        assert!(optional(vec![main("demo/A"), service("META-INF/services/mezz.jei.api.Other")]));
    }

    /// A class `name` that names the class `owner` and has the annotation `@<ty>`, as `Lx/A;`, without values.
    fn class_marked(name: &str, owner: &str, ty: &str) -> Vec<u8> {
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 7];
        c.extend(utf8(name));
        c.extend([7, 0, 1]);
        c.extend(utf8(owner));
        c.extend([7, 0, 3]);
        c.extend(utf8("RuntimeVisibleAnnotations"));
        c.extend(utf8(ty));
        // One attribute, 6 bytes long: a list with one annotation, of type 6, without values.
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 5, 0, 0, 0, 6, 0, 1, 0, 6, 0, 0]);
        c
    }

    /// A class `name` with the text `text` in its code.
    fn class_with_text(name: &str, text: &str) -> Vec<u8> {
        let utf8 = |s: &str| [&[1u8][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat();
        let mut c = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65, 0, 5];
        c.extend(utf8(name));
        c.extend([7, 0, 1]);
        c.extend(utf8(text));
        c.extend([8, 0, 3]);
        c.extend([0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        c
    }

    /// The mixin class of [`mixin`], into the game, that also names `class` in its code.
    fn mixin_naming(class: &str) -> Vec<u8> {
        let mut code = mixin(1, 0, 0);
        let end = code.windows(12).position(|w| w == [0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1]).unwrap();
        code.splice(end..end, [&[1, 0, class.len() as u8][..], class.as_bytes(), &[7, 0, 10]].concat());
        code[9] += 2;
        let target = code.windows(6).position(|w| w == b"La/B0;").unwrap();
        code[target..target + 6].copy_from_slice(b"Lsun/;");
        code
    }

    #[test]
    fn what_only_neoforge_brings_counts_in_a_jar_that_is_only_for_fabric() {
        let fabric = ("fabric.mod.json", mod_json("demo", None));
        let neoforge = ("META-INF/neoforge.mods.toml", neoforge_toml("demo", ""));
        let owner = "org/apache/maven/artifact/versioning/ArtifactVersion";
        let others = |metadata: &[(&'static str, Vec<u8>)]| {
            let page = ("demo/Page.class", class_calling("demo/Page", owner, "get"));
            let whole = jar(&[metadata, &[page]].concat());
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| scan(&Library::default(), jar).unwrap().other_code.len());
            assert_eq!(a, b);
            a
        };
        assert_eq!(others(std::slice::from_ref(&fabric)), 1);
        assert_eq!(others(std::slice::from_ref(&neoforge)), 0);
        // For both loaders, whichever file comes first.
        assert_eq!(others(&[fabric.clone(), neoforge.clone()]), 0);
        assert_eq!(others(&[neoforge.clone(), fabric.clone()]), 0);
    }

    #[test]
    fn a_mixin_into_another_mod_does_not_count_its_code() {
        // A mixin into `a.B0` that also names the class in its code: two constants more, after its own ten.
        let mut code = mixin(1, 0, 0);
        let end = code.windows(12).position(|w| w == [0, 33, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1]).unwrap();
        code.splice(end..end, [&[1, 0, 4][..], b"a/B0", &[7, 0, 10]].concat());
        code[9] += 2;
        let found = |mixin: Vec<u8>| scan(&Library::default(), &small_mod("demo", vec![("demo/Mixin.class", mixin)])).unwrap();
        assert_eq!((found(code.clone()).compat_mixins, found(code.clone()).other_code), (vec!["a.B0".to_string()], vec![]));
        // The same class, but patching the game.
        let target = code.windows(6).position(|w| w == b"La/B0;").unwrap();
        code[target..target + 6].copy_from_slice(b"Lsun/;");
        assert_eq!(found(code).other_code, [OtherCode { package: "a".into(), classes: vec!["a.B0".into()] }]);
    }

    #[test]
    fn other_code_is_listed_by_package() {
        assert_eq!(package("net.caffeinemc.mods.sodium.api.Options"), "net.caffeinemc.mods");
        assert_eq!(package("dev.ryanhcode.Sable$Part"), "dev.ryanhcode");
        assert_eq!(package("Demo.Inner"), "Demo.Inner");
    }

    #[test]
    fn a_bundle_lists_what_its_copies_require() {
        let bundle = jar(&[
            ("fabric.mod.json", requiring("demo-bundle", &["demo-core"])),
            (
                "META-INF/jars/demo-core.jar",
                jar(&[
                    ("fabric.mod.json", requiring("demo-core", &["geckolib"])),
                    ("demo/Core.class", class("demo/Core", "getInstance")),
                ]),
            ),
        ]);
        let scan = scan(&Library::default(), &mod_page::slim(Cursor::new(&bundle)).unwrap()).unwrap();
        assert_eq!(scan.requires, [RequiredMod { id: "geckolib".into(), known: false }]);
    }

    fn members(scan: &Scan) -> Vec<String> {
        scan.unknown.iter().flat_map(|u| u.members.clone()).collect()
    }

    #[test]
    fn reads_the_copy_a_bundle_has_for_the_newest_game() {
        let game = &builds::newest(builds::Target::Horizon).game;
        let bundle = jar(&[
            ("fabric.mod.json", mod_json("demo-bundle", None)),
            (
                "META-INF/jars/demo-core.jar",
                jar(&[("fabric.mod.json", mod_json("demo-core", None)), ("demo/Core.class", class("demo/Core", "getInstance"))]),
            ),
            (
                "META-INF/jars/demo-f0.jar",
                jar(&[("fabric.mod.json", mod_json("demo", Some("~1.21"))), ("demo/Old.class", class("demo/Old", "oldName"))]),
            ),
            (
                "META-INF/jars/demo-f4.jar",
                jar(&[
                    ("fabric.mod.json", mod_json("demo", Some(&format!("~{game}")))),
                    ("demo/New.class", class("demo/New", "getWindow")),
                ]),
            ),
            ("META-INF/jars/library.jar", jar(&[("lib/Lib.class", class("lib/Lib", "libraryName"))])),
        ]);
        // As the site and the command line read it: slimmed first.
        let slim = mod_page::slim(Cursor::new(&bundle)).unwrap();
        let scan = scan(&Library::default(), &slim).unwrap();
        assert_eq!(scan.bundled_read, ["demo-core.jar", "demo-f4.jar"]);
        assert_eq!(scan.bundled.len(), 4);
        assert_eq!(scan.classes, 2);
        assert_eq!(members(&scan), ["getInstance", "getWindow"]);
        assert_eq!(scan.mod_id, "demo-bundle");
    }

    #[test]
    fn of_jars_bundled_in_a_bundled_jar_only_the_ids_are_read() {
        let deepest = small_mod("deepest", vec![("META-INF/jars/not-a-jar.jar", b"broken".to_vec())]);
        let nested = (0..300)
            .fold(deepest, |inner, _| jar(&[("fabric.mod.json", mod_json("demo", None)), ("META-INF/jars/inner.jar", inner)]));
        let slim = mod_page::slim(Cursor::new(&nested)).unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(&slim)).unwrap();
        let inner = Limits::default().unpack(zip.by_name("META-INF/jars/inner.jar").unwrap(), 1 << 20).unwrap();
        let names: Vec<String> = zip::ZipArchive::new(Cursor::new(&inner)).unwrap().file_names().map(str::to_string).collect();
        assert_eq!(names, ["fabric.mod.json", "META-INF/jars/inner.jar"]);
        // Not all 300: the ids are looked for a few jars deep.
        assert!(slim.len() < 4096, "{}", slim.len());
        for jar in [&nested, &slim] {
            let found = scan(&Library::default(), jar).unwrap();
            assert_eq!((found.classes, found.bundled_read), (0, vec!["inner.jar".to_string()]));
        }
    }

    #[test]
    fn slimming_counts_what_it_copies_and_unpacks() {
        let demo = small_mod("demo", vec![]);
        let bundle = jar(&[("fabric.mod.json", mod_json("bundle", None)), ("META-INF/jars/demo.jar", demo.clone())]);
        for jar in [&demo, &bundle] {
            let limits = Limits::default();
            assert!(mod_page::slim_within(Cursor::new(jar), &limits).is_ok());
            limits.unpacked.set(150);
            assert!(mod_page::slim_within(Cursor::new(jar), &limits).unwrap_err().contains("unpacks to too much"));
        }
    }

    #[test]
    fn a_jar_with_its_own_code_reads_no_bundled_jar() {
        let with_code = jar(&[
            ("fabric.mod.json", mod_json("demo", None)),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            (
                "META-INF/jars/other-mod.jar",
                jar(&[("fabric.mod.json", mod_json("other", None)), ("o/O.class", class("o/O", "getWindow"))]),
            ),
        ]);
        let slim = mod_page::slim(Cursor::new(&with_code)).unwrap();
        let scan = scan(&Library::default(), &slim).unwrap();
        assert!(scan.bundled_read.is_empty());
        assert_eq!(scan.bundled, ["other-mod.jar"]);
        assert_eq!(members(&scan), ["getInstance"]);
    }

    /// A bundled jar with one class that uses `uses`.
    fn part(metadata: Option<Vec<u8>>, uses: &str) -> Vec<u8> {
        let code = ("p/Part.class", class("p/Part", uses));
        jar(&metadata.map(|m| ("fabric.mod.json", m)).into_iter().chain([code]).collect::<Vec<_>>())
    }

    #[test]
    fn a_mods_own_bundled_part_is_read_next_to_its_code() {
        let generated = |id: &str| format!(r#"{{"id":"{id}","custom":{{"fabric-loom:generated":true}}}}"#).into_bytes();
        let with_code = jar(&[
            ("fabric.mod.json", br#"{"id":"demo_mod","name":"Demo"}"#.to_vec()),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            // `-` and `_` are the same; the build tool puts the author's group in front.
            ("META-INF/jars/common.jar", part(Some(mod_json("demo-mod-common", None)), "commonName")),
            ("META-INF/jars/demo-mod-client-1.0.jar", part(Some(generated("com_example_demo-mod-client")), "clientName")),
            // Other mods, whatever their names, versions and packages, and a library.
            ("META-INF/jars/demo.jar", part(Some(mod_json("demo", None)), "demoName")),
            ("META-INF/jars/demo-models.jar", part(Some(mod_json("demo-models", None)), "modelsName")),
            ("META-INF/jars/for-demo.jar", part(Some(mod_json("addon-demo-mod", None)), "addonName")),
            ("META-INF/jars/battery.jar", part(Some(generated("net_example_battery")), "batteryName")),
            ("META-INF/jars/demo-mod-library.jar", part(None, "libraryName")),
        ]);
        let slim = mod_page::slim(Cursor::new(&with_code)).unwrap();
        for jar in [&with_code, &slim] {
            let scan = scan(&Library::default(), jar).unwrap();
            assert_eq!(scan.bundled_read, ["common.jar", "demo-mod-client-1.0.jar"]);
            assert_eq!((scan.classes, scan.bundled.len(), scan.mod_id.as_str()), (3, 7, "demo_mod"));
            assert_eq!(members(&scan), ["clientName", "commonName", "getInstance"]);
            assert!(scan.bundled_maybe.is_empty());
        }
    }

    #[test]
    fn the_part_for_the_jars_own_minecraft_is_read() {
        // Each target's newest build plays another Minecraft; the site checks files for either.
        for (outer, read) in [("~26.3", "old.jar"), (">=26.3", "new.jar"), ("~26.4", "new.jar"), ("~26.2", "older.jar")] {
            for code in [true, false] {
                let mut files = vec![
                    ("fabric.mod.json", mod_json("demo", Some(outer))),
                    ("META-INF/jars/older.jar", part(Some(mod_json("demo-a", Some("~26.2"))), "olderName")),
                    ("META-INF/jars/old.jar", part(Some(mod_json("demo-b", Some("~26.3"))), "oldName")),
                    ("META-INF/jars/new.jar", part(Some(mod_json("demo-c", Some("~26.4"))), "newName")),
                ];
                if code {
                    files.push(("demo/Main.class", class("demo/Main", "getInstance")));
                }
                let whole = jar(&files);
                let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
                for jar in [&whole, &slim] {
                    assert_eq!(scan(&Library::default(), jar).unwrap().bundled_read, [read], "{outer}");
                }
            }
        }
    }

    /// The bundled jars read of a Fabric mod `id` for `minecraft` with code of its own, the same from the
    /// whole jar and the slimmed one.
    fn parts_read(id: &str, minecraft: Option<&str>, bundled: &[(&str, Vec<u8>)]) -> Vec<String> {
        let names: Vec<String> = bundled.iter().map(|(name, _)| format!("META-INF/jars/{name}")).collect();
        let mut files = vec![("fabric.mod.json", mod_json(id, minecraft)), ("d/D.class", class("d/D", "getInstance"))];
        files.extend(names.iter().zip(bundled).map(|(name, (_, metadata))| (name.as_str(), part(Some(metadata.clone()), "x"))));
        let whole = jar(&files);
        let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
        let [a, b] = [&whole, &slim].map(|jar| scan(&Library::default(), jar).unwrap().bundled_read);
        assert_eq!(a, b);
        a
    }

    #[test]
    fn a_library_of_a_group_named_like_the_mod_is_no_part() {
        let read = |own: &str, id: &str, file: &str| {
            let generated = format!(r#"{{"id":"{id}","custom":{{"fabric-loom:generated":true}}}}"#).into_bytes();
            !parts_read(own, None, &[(file, generated)]).is_empty()
        };
        assert!(!read("wynntils", "com_wynntils_hades_hades", "hades-0.6.0.jar"));
        assert!(!read("wynntils", "com_wynntils_hades", "hades-0.6.0.jar"));
        for host in ["io_github", "com_github", "io_gitlab", "com_gitlab"] {
            assert!(!read("wynntils", &format!("{host}_wynntils_hades"), "hades-0.6.0.jar"), "{host}");
            assert!(read("wynntils", &format!("{host}_someone_wynntils_hades"), "hades-0.6.0.jar"), "{host}");
        }
        assert!(!read("config", "com_typesafe_config", "config-1.4.3.jar"));
        assert!(!read("demo", "net_example_demo_common", "renamed.jar"));
        // The jar's name, or a group of the mod's own.
        assert!(read("demo_mod", "net_example_demo-mod-common", "demo-mod-common-1.0+26.3.jar"));
        assert!(read("wynntils", "com_wynntils_wynntils-common", "wynntils-common-1.0.jar"));
        assert!(read("demo", "me_example_demo_dm-core", "dm-core-1.0.jar"));
    }

    #[test]
    fn a_part_is_read_for_a_minecraft_that_is_not_listed() {
        for (outer, inner, other) in [
            ("1.21.11", "1.21.11", "1.21.10"),
            ("~1.21.11", ">=1.21.11", "~26.3"),
            (">=1.21.9 <1.22", "~1.21", "1.21.8"),
            ("~26.4.2", "26.4.2", "26.4.1"),
        ] {
            let bundled = [
                ("right.jar", mod_json("demo-a", Some(inner))),
                ("wrong.jar", mod_json("demo-b", Some(other))),
                ("any.jar", mod_json("demo-c", None)),
            ];
            assert_eq!(parts_read("demo", Some(outer), &bundled), ["right.jar", "any.jar"], "{outer}");
        }
        // No version it names is one it is for: still the mod's own part.
        assert_eq!(parts_read("demo", Some("<1.21"), &[("any.jar", mod_json("demo-c", None))]), ["any.jar"]);

        let range = "[1.21.11,1.22)";
        let neoforge = jar(&[
            (
                "META-INF/neoforge.mods.toml",
                neoforge_toml("demo", &format!("[[dependencies.demo]]\nmodId = \"minecraft\"\nversionRange = \"{range}\"\n")),
            ),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jarjar/right.jar", neoforge_copy("demo_a", "[1.21.11]", &[], &[("d/D.class", class("d/D", "x"))])),
            ("META-INF/jarjar/wrong.jar", neoforge_copy("demo_b", "[26.3,)", &[], &[("l/L.class", class("l/L", "x"))])),
        ]);
        let slim = mod_page::slim(Cursor::new(&neoforge)).unwrap();
        for jar in [&neoforge, &slim] {
            assert_eq!(scan(&Library::default(), jar).unwrap().bundled_read, ["right.jar"]);
        }
    }

    #[test]
    fn says_when_an_unread_jar_may_be_part_of_the_mod() {
        let with = |bundled: &str, inner: Vec<u8>| {
            let name = format!("META-INF/jars/{bundled}");
            let own = br#"{"id":"demo_dummy","name":"Demo Mod"}"#.to_vec();
            let whole = jar(&[("fabric.mod.json", own), ("d/D.class", class("d/D", "getInstance")), (&name, inner)]);
            let slim = mod_page::slim(Cursor::new(&whole)).unwrap();
            let [a, b] = [&whole, &slim].map(|jar| scan(&Library::default(), jar).unwrap().bundled_maybe);
            assert_eq!(a, b);
            a
        };
        assert_eq!(with("DemoMod-1.0-mod.jar", part(None, "x")), ["DemoMod-1.0-mod.jar"]);
        assert!(with("battery-2.1.0.jar", part(None, "x")).is_empty());
        assert!(with("demo-mod-common.jar", part(Some(mod_json("demo-dummy-common", None)), "x")).is_empty());
    }

    #[test]
    fn a_neoforge_mods_own_part_is_read_next_to_its_code() {
        let with_code = jar(&[
            ("META-INF/neoforge.mods.toml", neoforge_toml("demo", "")),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jarjar/mod.jar", neoforge_copy("demo", "[26,)", &[], &[("d/D.class", class("d/D", "getWindow"))])),
            ("META-INF/jarjar/lib.jar", neoforge_copy("demolib", "[26,)", &[], &[("l/L.class", class("l/L", "libName"))])),
        ]);
        let slim = mod_page::slim(Cursor::new(&with_code)).unwrap();
        for jar in [&with_code, &slim] {
            let scan = scan(&Library::default(), jar).unwrap();
            assert_eq!(scan.bundled_read, ["mod.jar"]);
            assert_eq!(members(&scan), ["getInstance", "getWindow"]);
        }
    }

    fn neoforge_toml(id: &str, rest: &str) -> Vec<u8> {
        format!("[[mods]]\nmodId = \"{id}\"\nversion = \"1.0\"\n{rest}").into_bytes()
    }

    #[test]
    fn lists_the_jars_a_neoforge_mod_bundles() {
        let with_code = jar(&[
            ("META-INF/neoforge.mods.toml", neoforge_toml("demo", "")),
            ("demo/Main.class", class("demo/Main", "getInstance")),
            ("META-INF/jarjar/metadata.json", b"{}".to_vec()),
            ("META-INF/jarjar/library.jar", jar(&[("lib/Lib.class", class("lib/Lib", "libraryName"))])),
            // Fabric's folder: NeoForge doesn't load it.
            ("META-INF/jars/fabric-only.jar", jar(&[("f/F.class", class("f/F", "fabricName"))])),
        ]);
        let slim = mod_page::slim(Cursor::new(&with_code)).unwrap();
        for jar in [&with_code, &slim] {
            let scan = scan(&Library::default(), jar).unwrap();
            assert_eq!(scan.bundled, ["library.jar"]);
            assert!(scan.bundled_read.is_empty());
            assert_eq!(members(&scan), ["getInstance"]);
        }
    }

    /// A bundled NeoForge mod `id` for the Minecraft versions in `range`, requiring `mods`.
    fn neoforge_copy(id: &str, range: &str, mods: &[&str], classes: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut rest = format!("[[dependencies.{id}]]\nmodId = \"minecraft\"\ntype = \"required\"\nversionRange = \"{range}\"\n");
        for m in mods {
            rest += &format!("[[dependencies.{id}]]\nmodId = \"{m}\"\ntype = \"required\"\n");
        }
        let mut entries = vec![("META-INF/neoforge.mods.toml", neoforge_toml(id, &rest))];
        entries.extend(classes.iter().cloned());
        jar(&entries)
    }

    #[test]
    fn reads_the_mods_a_neoforge_bundle_holds() {
        let game = &builds::newest(builds::Target::Horizon).game;
        let bundle = jar(&[
            ("META-INF/neoforge.mods.toml", neoforge_toml("demo_bundle", "")),
            ("META-INF/jarjar/metadata.json", b"{}".to_vec()),
            (
                "META-INF/jarjar/demo-core.jar",
                neoforge_copy("demo_core", "[26,)", &["geckolib"], &[("demo/Core.class", class("demo/Core", "getInstance"))]),
            ),
            (
                "META-INF/jarjar/demo-screen.jar",
                neoforge_copy(
                    "demo_screen",
                    &format!("[{game}]"),
                    &["demo_core"],
                    &[("demo/Screen.class", class("demo/Screen", "getWindow"))],
                ),
            ),
            (
                "META-INF/jarjar/demo-old.jar",
                neoforge_copy("demo_old", "[1.21,1.22)", &["curios"], &[("demo/Old.class", class("demo/Old", "oldName"))]),
            ),
            ("META-INF/jarjar/library.jar", jar(&[("lib/Lib.class", class("lib/Lib", "libraryName"))])),
        ]);
        let slim = mod_page::slim(Cursor::new(&bundle)).unwrap();
        let scan = scan(&Library::default(), &slim).unwrap();
        assert_eq!(scan.loader, meta::Loader::NeoForge);
        assert_eq!(scan.mod_id, "demo_bundle");
        assert_eq!(scan.bundled_read, ["demo-core.jar", "demo-screen.jar"]);
        assert_eq!(scan.bundled_unread(), ["demo-old.jar", "library.jar"]);
        assert_eq!(scan.classes, 2);
        assert_eq!(members(&scan), ["getInstance", "getWindow"]);
        assert_eq!(scan.requires, [RequiredMod { id: "geckolib".into(), known: false }]);
    }
}
