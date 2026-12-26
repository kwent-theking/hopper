//! The library: one TOML file per mapping (see `library/README.md`).

use crate::builds::Target;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Entry {
    /// The file's path inside `library/`, without `.toml`.
    #[serde(skip_deserializing)]
    pub id: String,
    pub from: From,
    pub to: To,
    pub info: Info,
    /// What it becomes on Sunrise, when that differs from `to` and `info.notes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunrise: Option<Sunrise>,
}

/// An entry on Sunrise, where Sunrise does it another way than Horizon: what it becomes there
/// (one of `hook`, `host`, `api`, or none to keep `[to]`), the note to read instead of
/// `info.notes`, and its status there when it differs (Sunrise has an API Horizon lacks).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Sunrise {
    pub hook: Option<String>,
    pub host: Option<String>,
    pub api: Option<String>,
    pub notes: String,
    pub status: Option<Status>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct From {
    pub loader: String,
    pub class: String,
    pub member: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct To {
    pub hook: Option<String>,
    pub host: Option<String>,
    /// A mod API type or function that isn't a host call (`mod_api::Text::literal`).
    pub api: Option<String>,
    /// Plain Rust: nothing from Horizon is needed (`f32::clamp`).
    pub rust: Option<String>,
    pub missing: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Direct,
    Partial,
    Missing,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Info {
    pub status: Status,
    pub notes: String,
    pub since_api: String,
    /// Only with [`Status::Missing`]: a port does the same job with it left out, so it doesn't
    /// make the verdict *hard*.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub minor: bool,
    /// Lines of code in public Horizon mods that use what the entry names, each a link to a fixed commit.
    #[serde(default)]
    pub seen_in: Vec<String>,
}

impl Entry {
    /// The names this entry answers for: its class and member, then each alias (`Class` or `Class#member`).
    pub fn keys(&self) -> impl Iterator<Item = (&str, Option<&str>)> {
        std::iter::once((self.from.class.as_str(), self.from.member.as_deref())).chain(self.from.aliases.iter().map(|a| {
            match a.split_once('#') {
                Some((c, m)) => (c, Some(m)),
                None => (a.as_str(), None),
            }
        }))
    }

    /// What it becomes on Horizon, in a few words.
    pub fn target(&self) -> String {
        if let Some(h) = &self.to.hook {
            format!("hook {h}")
        } else if let Some(h) = self.to.host.as_ref().or(self.to.api.as_ref()) {
            h.clone()
        } else if let Some(r) = &self.to.rust {
            format!("plain Rust: {r}")
        } else {
            match self.to.missing.as_deref() {
                Some("unrequested") | None => "no Horizon API yet".to_string(),
                Some(url) => format!("no Horizon API yet ({url})"),
            }
        }
    }

    /// What it becomes on `target`, and what to read about it there. A `[sunrise]` table with
    /// only `notes` (and `status`) keeps the mapping of `[to]`, unless Sunrise has nothing for it.
    pub fn on(&self, target: Target) -> On<'_> {
        let horizon = On {
            hook: self.to.hook.as_deref(),
            host: self.to.host.as_deref().or(self.to.api.as_deref()),
            shown: self.target(),
            notes: &self.info.notes,
            status: self.info.status,
        };
        let status = self.sunrise.as_ref().and_then(|s| s.status).unwrap_or(self.info.status);
        if target == Target::Sunrise && status == Status::Missing {
            // Horizon's name, or the issue that asks Horizon for it, would mislead here.
            let notes = self.sunrise.as_ref().map_or(self.info.notes.as_str(), |s| &s.notes);
            return On { hook: None, host: None, shown: "no Sunrise API yet".to_string(), notes, status };
        }
        match (target, &self.sunrise) {
            (Target::Sunrise, Some(s)) => {
                let notes = &s.notes;
                match (&s.hook, s.host.as_ref().or(s.api.as_ref())) {
                    (Some(h), _) => On { hook: Some(h), host: None, shown: format!("hook {h}"), notes, status },
                    (None, Some(h)) => On { hook: None, host: Some(h), shown: h.clone(), notes, status },
                    (None, None) => On { notes, status, ..horizon },
                }
            }
            _ => horizon,
        }
    }
}

/// An entry as it reads on one target: see [`Entry::on`].
pub struct On<'a> {
    pub hook: Option<&'a str>,
    /// The host function or API.
    pub host: Option<&'a str>,
    /// What it becomes, in a few words.
    pub shown: String,
    pub notes: &'a str,
    pub status: Status,
}

#[derive(Debug, Default)]
pub struct Library {
    pub entries: Vec<Entry>,
    /// Made at the first lookup.
    index: OnceLock<Index>,
}

/// Where each name is in [`Library::entries`]: a mod is looked up by thousands of names.
#[derive(Debug, Default)]
struct Index {
    /// The entries with a key for each class, in the library's order.
    by_class: HashMap<String, Vec<usize>>,
    by_id: HashMap<String, usize>,
    /// See [`Library::known_classes`].
    known: BTreeSet<String>,
}

/// The most threads the library is read on: it is thousands of small files, and opening them takes the most time.
const MAX_READERS: usize = 8;

impl Library {
    pub fn new(entries: Vec<Entry>) -> Self {
        Self { entries, index: OnceLock::new() }
    }

    /// Reads every `*.toml` under `dir`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let mut files = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for item in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
                let path = item.map_err(|e| e.to_string())?.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "toml") {
                    files.push(path);
                }
            }
        }
        let read = |path: &PathBuf| {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut entry: Entry = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let rel = path.strip_prefix(dir).unwrap_or(path).with_extension("");
            entry.id = rel.to_string_lossy().replace('\\', "/");
            Ok(entry)
        };
        let readers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(MAX_READERS);
        let share = files.len().div_ceil(readers).max(1);
        let parts: Vec<Result<Vec<Entry>, String>> = std::thread::scope(|scope| {
            let parts: Vec<_> = files.chunks(share).map(|part| scope.spawn(move || part.iter().map(read).collect())).collect();
            parts.into_iter().map(|part| part.join().expect("reading an entry doesn't panic")).collect()
        });
        let mut entries = Vec::with_capacity(files.len());
        for part in parts {
            entries.extend(part?);
        }
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self::new(entries))
    }

    /// The library as `/api/library/full` sends it: a JSON list of entries, each with its `id`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let list: Vec<serde_json::Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let entries = list
            .into_iter()
            .map(|v| {
                let id = v["id"].as_str().unwrap_or_default().to_string();
                let mut entry: Entry = serde_json::from_value(v).map_err(|e| format!("{id}: {e}"))?;
                entry.id = id;
                Ok(entry)
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Self::new(entries))
    }

    fn index(&self) -> &Index {
        self.index.get_or_init(|| {
            let mut index = Index::default();
            for (at, entry) in self.entries.iter().enumerate() {
                index.by_id.insert(entry.id.clone(), at);
                for (class, _) in entry.keys() {
                    let found = index.by_class.entry(class.to_string()).or_default();
                    if found.last() != Some(&at) {
                        found.push(at);
                    }
                    let mut c = class;
                    index.known.insert(c.to_string());
                    while let Some((outer, _)) = c.rsplit_once('$') {
                        index.known.insert(outer.to_string());
                        c = outer;
                    }
                }
            }
            index
        })
    }

    /// The entry with that id.
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.index().by_id.get(id).map(|&at| &self.entries[at])
    }

    /// Every class the library has an entry for: the class itself, one of its members or a class nested
    /// in it (`Outer$Inner` makes `Outer` known too).
    pub fn known_classes(&self) -> &BTreeSet<String> {
        &self.index().known
    }

    /// Every entry for `class` (and `member`): the ones that name the member when there are any, else the
    /// ones for the whole class. What an entry says about one member is more exact than what another says
    /// about its class.
    pub fn find(&self, class: &str, member: Option<&str>) -> Vec<&Entry> {
        let at = self.index().by_class.get(class).map(Vec::as_slice).unwrap_or_default();
        let named = |member: Option<&str>| -> Vec<&Entry> {
            let entries = at.iter().map(|&at| &self.entries[at]);
            entries.filter(|e| e.keys().any(|(c, m)| c == class && m == member)).collect()
        };
        match named(member) {
            found if found.is_empty() && member.is_some() => named(None),
            found => found,
        }
    }
}

/// The repository's own library, read once for all the tests that need it.
#[cfg(test)]
pub(crate) fn whole() -> &'static Library {
    static WHOLE: OnceLock<Library> = OnceLock::new();
    WHOLE.get_or_init(|| Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../library")).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(class: &str, member: Option<&str>, aliases: &[&str]) -> Entry {
        let member = member.map(|m| format!("member = \"{m}\"\n")).unwrap_or_default();
        let aliases = aliases.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(", ");
        toml::from_str(&format!(
            "[from]\nloader = \"fabric\"\nclass = \"{class}\"\n{member}aliases = [{aliases}]\n\n[to]\nrust = \"x\"\n\n\
             [info]\nstatus = \"partial\"\nnotes = \"x\"\nsince_api = \"0.1\"\n"
        ))
        .unwrap()
    }

    #[test]
    fn an_entry_for_the_member_answers_before_one_for_the_class() {
        let lib = Library::new(vec![
            entry("a.Channel", None, &[]),
            entry("a.Channel", Some("stop"), &["a.Channel#play"]),
            entry("a.Sound", Some("play"), &[]),
        ]);
        let targets = |class, member| lib.find(class, member).iter().map(|e| e.from.member.clone()).collect::<Vec<_>>();
        assert_eq!(targets("a.Channel", Some("stop")), [Some("stop".to_string())]);
        assert_eq!(targets("a.Channel", Some("play")), [Some("stop".to_string())]);
        assert_eq!(targets("a.Channel", Some("pause")), [None]);
        assert_eq!(targets("a.Channel", None), [None]);
        assert!(targets("a.Sound", Some("stop")).is_empty());
        assert!(targets("a.Sound", None).is_empty());
    }

    #[test]
    fn known_classes_match_whole_names() {
        let lib = Library::new(vec![
            entry("com.mojang.datafixers.Products$P2", Some("apply"), &["com.mojang.datafixers.Products$P3#apply"]),
            entry("net.minecraft.world.item.Items", None, &[]),
            entry("net.minecraft.client.gui.Gui", Some("render"), &[]),
        ]);
        let known = lib.known_classes();
        // Every name an entry matched through, not only its first one.
        assert!(known.contains("com.mojang.datafixers.Products$P2"));
        assert!(known.contains("com.mojang.datafixers.Products$P3"));
        // A class with an entry for one of its nested classes or members.
        assert!(known.contains("com.mojang.datafixers.Products"));
        assert!(known.contains("net.minecraft.client.gui.Gui"));
        // Whole names only: Items doesn't make Item known, P3 doesn't make P30 known.
        assert!(known.contains("net.minecraft.world.item.Items"));
        assert!(!known.contains("net.minecraft.world.item.Item"));
        assert!(!known.contains("com.mojang.datafixers.Products$P30"));
        assert!(!known.contains("com.mojang.datafixers"));
    }

    #[test]
    fn entries_read_per_target() {
        let lib = whole();
        let entry = |id: &str| lib.entry(id).unwrap();

        // Sunrise has an API Horizon lacks: another mapping and status there.
        let device = entry("missing/render-system-get-device");
        assert_eq!(device.on(Target::Horizon).status, Status::Missing);
        let on = device.on(Target::Sunrise);
        assert_eq!((on.shown.as_str(), on.status), ("hook frame_graph_setup", Status::Partial));

        // A table with only notes and status keeps the mapping.
        let offset = entry("types/block-behaviour-offset-type-xz");
        let (h, s) = (offset.on(Target::Horizon), offset.on(Target::Sunrise));
        assert_eq!((h.host, h.status), (s.host, Status::Partial));
        assert_eq!(s.status, Status::Direct);
        assert!(h.host.is_some() && s.notes != h.notes);

        // Sunrise's own way of a hook.
        assert_eq!(entry("events/brigadier-command-context").on(Target::Sunrise).hook, Some("register_client_commands"));
        assert_eq!(entry("events/brigadier-command-context").on(Target::Horizon).hook, Some("command"));

        // No Sunrise note talks about Horizon.
        for e in lib.entries.iter().filter_map(|e| e.sunrise.as_ref()) {
            assert!(!e.notes.contains("Horizon"), "{}", e.notes);
        }
    }
}
