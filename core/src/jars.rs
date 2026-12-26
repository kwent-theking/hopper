//! Jars that were downloaded before, as [`crate::mod_page::slim`] keeps them, so that checking thousands of mods again
//! only downloads what is new. They stay on the computer that downloaded them: Hopper has no right to pass them on.
//! Whoever takes one from here checks the mod's license first, each time.

use crate::builds::{self, Target};
use crate::mod_page::SLIM_VERSION;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// How an error starts when the computer is at fault (a full disk), not the mod. `scripts/survey.py` stops at one.
pub const CANT_SAVE: &str = "this computer can't save";

pub struct Jars {
    folder: PathBuf,
}

impl Jars {
    /// The jars in `dir` that this Hopper can use. What is kept of a jar depends on [`SLIM_VERSION`] and on the newest
    /// builds' Minecraft (see [`crate::meta::Parts`]), so each has its own folder.
    /// `scripts/survey.py` deletes old jars by these names (`KEPT_JAR`): change them there too.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let games = Target::ALL.map(|t| builds::newest(t).game.as_str()).join("-");
        let folder = dir.join(format!("{SLIM_VERSION}-{games}"));
        std::fs::create_dir_all(&folder).map_err(|e| format!("{CANT_SAVE} {}: {e}", folder.display()))?;
        Ok(Self { folder })
    }

    /// Where the jar with this SHA-512 is kept. None when that isn't one: it becomes the file's name.
    pub fn path(&self, sha512: &str) -> Option<PathBuf> {
        let ok = sha512.len() == 128 && sha512.bytes().all(|b| b.is_ascii_hexdigit());
        ok.then(|| self.folder.join(format!("{}.jar", sha512.to_ascii_lowercase())))
    }

    /// The jar, when it is kept and still as it was: a damaged one is as good as none, and gets replaced. Its file's time says when it was last used, for whoever deletes old ones.
    pub fn get(&self, sha512: &str) -> Option<Vec<u8>> {
        let path = self.path(sha512)?;
        let mut jar = std::fs::read(&path).ok()?;
        let sum = jar.split_off(jar.len().checked_sub(size_of::<u64>())?);
        if sum != checksum(&jar) {
            return None;
        }
        let _ = std::fs::File::options().append(true).open(&path).and_then(|f| f.set_modified(SystemTime::now()));
        Some(jar)
    }

    pub fn put(&self, sha512: &str, slim: &[u8]) -> Result<(), String> {
        self.path(sha512).map_or(Ok(()), |path| write_whole(&path, &[slim, &checksum(slim)].concat()))
    }
}

/// Kept after each jar, to notice when the file is damaged (FNV-1a). The SHA-512 is of the whole jar, so it can't.
fn checksum(jar: &[u8]) -> [u8; 8] {
    jar.iter().fold(0xcbf2_9ce4_8422_2325_u64, |sum, b| (sum ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)).to_le_bytes()
}

/// Writes a file under another name until it is whole, so that a program stopped halfway leaves no half of one.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let part = path.with_extension(format!("{}.part", std::process::id()));
    std::fs::write(&part, bytes).and_then(|()| std::fs::rename(&part, path)).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        format!("{CANT_SAVE} {}: {e}", path.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jar_is_found_by_its_hash_only() {
        let dir = std::env::temp_dir().join(format!("hopper-jars-{}", std::process::id()));
        let jars = Jars::open(&dir).unwrap();
        let (one, other) = ("a1".repeat(64), "b2".repeat(64));
        assert_eq!(jars.get(&one), None);
        jars.put(&one, b"slim").unwrap();
        assert_eq!((jars.get(&one).as_deref(), jars.get(&other)), (Some(&b"slim"[..]), None));
        // Nothing half-written is left, and what isn't a hash names no file.
        assert_eq!(std::fs::read_dir(&jars.folder).unwrap().count(), 1);
        for bad in ["", "a1", "../../x", &"/".repeat(128)] {
            jars.put(bad, b"slim").unwrap();
            assert_eq!((jars.path(bad), jars.get(bad)), (None, None));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_damaged_jar_is_not_used_and_gets_replaced() {
        let dir = std::env::temp_dir().join(format!("hopper-jars-damaged-{}", std::process::id()));
        let jars = Jars::open(&dir).unwrap();
        let hash = "a1".repeat(64);
        jars.put(&hash, b"a slim jar").unwrap();
        let file = jars.path(&hash).unwrap();
        let whole = std::fs::read(&file).unwrap();
        let mut changed = whole.clone();
        changed[3] ^= 1;
        for damaged in [&whole[..whole.len() - 1], &whole[1..], &changed, b"", b"half"] {
            std::fs::write(&file, damaged).unwrap();
            assert_eq!(jars.get(&hash), None);
        }
        jars.put(&hash, b"a slim jar").unwrap();
        assert_eq!(jars.get(&hash).as_deref(), Some(&b"a slim jar"[..]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_cant_be_saved_is_the_computers_fault() {
        let dir = std::env::temp_dir().join(format!("hopper-jars-none-{}", std::process::id()));
        assert!(write_whole(&dir.join("report.json"), b"{}").unwrap_err().starts_with(CANT_SAVE));
    }

    #[test]
    fn using_a_jar_makes_it_new_again() {
        let dir = std::env::temp_dir().join(format!("hopper-jars-used-{}", std::process::id()));
        let jars = Jars::open(&dir).unwrap();
        let hash = "a1".repeat(64);
        jars.put(&hash, b"slim").unwrap();
        let file = std::fs::File::options().append(true).open(jars.path(&hash).unwrap()).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        jars.get(&hash).unwrap();
        assert!(file.metadata().unwrap().modified().unwrap() > SystemTime::UNIX_EPOCH);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
