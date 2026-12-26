//! `hopper worker`: checks many mods, one after another, for `scripts/survey.py`. Each line it reads is a job, a mod
//! with what Modrinth says of it: the survey asks Modrinth about hundreds of mods at once, and this asks it only for
//! jars. Each line it writes answers a job. A mod that breaks it, or takes too long, stops only this program, and the
//! survey starts another.

use hopper_core::builds::Target;
use hopper_core::jars::{Jars, write_whole};
use hopper_core::library::Library;
use hopper_core::modrinth::{self, Resolved};
use hopper_core::{Overall, Report};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

/// A job that takes longer ends the program with [`TOO_LONG`], after at most twice this.
const LONGEST: Duration = Duration::from_secs(300);
const TOO_LONG: i32 = 124;

#[derive(Deserialize)]
struct Job {
    slug: String,
    /// Modrinth's answer for the project.
    project: Value,
    /// Its versions, in any order: none yet, the newest few, or with `all` every one.
    versions: Option<Vec<Value>>,
    #[serde(default)]
    all: bool,
    /// The file the report goes to.
    report: PathBuf,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Answer {
    /// The license allows porting, so the job is needed again with these versions.
    Needs(Versions),
    /// The report is written.
    Done(Overall),
    Error(String),
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Versions {
    Newest,
    All,
}

pub fn run(library: &Library, jars: &Path, max_jar: u64) -> Result<(), String> {
    /// One more when a job starts and when it ends, so odd during one.
    static STEPS: AtomicU64 = AtomicU64::new(0);
    let jars = Jars::open(jars)?;
    let mut out = std::io::stdout().lock();
    std::thread::spawn(|| {
        wait_for_long_job(&STEPS, LONGEST);
        std::process::exit(TOO_LONG);
    });
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        STEPS.fetch_add(1, Relaxed);
        let job: Job = serde_json::from_str(&line).map_err(|e| format!("a job that can't be read: {e}"))?;
        let answer = answer(library, &jars, max_jar, job).unwrap_or_else(Answer::Error);
        STEPS.fetch_add(1, Relaxed);
        let answer = serde_json::to_string(&answer).map_err(|e| e.to_string())?;
        writeln!(out, "{answer}").and_then(|()| out.flush()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Returns once one job has taken longer than `longest`.
fn wait_for_long_job(steps: &AtomicU64, longest: Duration) {
    loop {
        let before = steps.load(Relaxed);
        std::thread::sleep(longest);
        if before % 2 == 1 && steps.load(Relaxed) == before {
            return;
        }
    }
}

/// What [`modrinth::fetch`] does, with the lookups already made. The license comes first, also for a jar that is kept.
fn answer(library: &Library, jars: &Jars, max_jar: u64, job: Job) -> Result<Answer, String> {
    let project = modrinth::read_project(&job.project, &job.slug)?;
    if let Some(checked) = modrinth::stopped(&project, false) {
        return save(&job.report, checked.report);
    }
    let Some(versions) = job.versions else { return Ok(Answer::Needs(Versions::Newest)) };
    let versions = modrinth::as_listed(versions);
    if !job.all && !modrinth::settled(&job.project, &versions) {
        return Ok(Answer::Needs(Versions::All));
    }
    match modrinth::plan(&job.project, project, &Value::Array(versions), None, max_jar)? {
        Resolved::Stopped(checked, _) => save(&job.report, checked.report),
        Resolved::Ready(project, version) => {
            let jar = modrinth::download_once(&version, max_jar, jars)?;
            save(&job.report, modrinth::report(library, &project, &version, &jar, false)?.report)
        }
    }
}

/// Writes the report as `hopper check --json --all` prints it.
fn save(path: &Path, report: Report) -> Result<Answer, String> {
    let report = report.for_game(Target::Horizon);
    write_whole(path, &serde_json::to_vec(&report).map_err(|e| e.to_string())?)?;
    Ok(Answer::Done(report.verdict))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A folder for a test's files, deleted when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("hopper-worker-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn job(&self, license: &str, versions: Option<Vec<Value>>, all: bool) -> Job {
            let project = json!({"project_type": "mod", "slug": "demo", "title": "Demo", "license": {"id": license},
                "loaders": ["fabric"], "game_versions": ["26.2", "26.3"]});
            Job { slug: "demo".into(), project, versions, all, report: self.0.join("demo.json") }
        }

        fn ask(&self, job: Job) -> Result<Answer, String> {
            answer(&Library::default(), &Jars::open(&self.0).unwrap(), 1000, job)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn version(game: &str, sha512: &str) -> Value {
        json!({"id": "a1B2c3D4", "version_number": "1.0", "loaders": ["fabric"], "game_versions": [game], "files": [{"primary": true,
            "filename": "demo.jar", "size": 100, "url": "https://cdn.modrinth.com/demo.jar", "hashes": {"sha512": sha512}}]})
    }

    #[test]
    fn only_a_job_that_stands_still_is_too_long() {
        let longest = Duration::from_millis(50);
        let steps = AtomicU64::new(0);
        std::thread::scope(|s| {
            let waiting = s.spawn(|| wait_for_long_job(&steps, longest));
            // Between two jobs it waits as long as it takes.
            std::thread::sleep(longest * 4);
            assert!(!waiting.is_finished());
            steps.fetch_add(1, Relaxed);
        });
    }

    #[test]
    fn asks_for_older_versions_only_when_they_matter() {
        let folder = Folder::new("versions");
        assert_eq!(folder.ask(folder.job("MIT", None, false)), Ok(Answer::Needs(Versions::Newest)));
        // The newest upload is for an older Minecraft than another version of the mod.
        let older = || Some(vec![version("26.2", "")]);
        assert_eq!(folder.ask(folder.job("MIT", older(), false)), Ok(Answer::Needs(Versions::All)));
        assert!(folder.ask(folder.job("MIT", Some(vec![]), true)).unwrap_err().contains("no Fabric or NeoForge version"));
        assert!(!folder.0.join("demo.json").exists(), "nothing was checked yet");
    }

    #[test]
    fn the_license_stops_a_mod_whose_jar_is_kept() {
        let folder = Folder::new("license");
        let mut jar = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        jar.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        jar.write_all(br#"{"id":"demo","name":"Demo"}"#).unwrap();
        // Kept under its hash, so nothing is downloaded: Modrinth has no such file.
        let hash = "ab".repeat(64);
        Jars::open(&folder.0).unwrap().put(&hash, &jar.finish().unwrap().into_inner()).unwrap();
        let check = |license: &str| {
            let done = folder.ask(folder.job(license, Some(vec![version("26.3", &hash)]), false)).unwrap();
            let report: Value = serde_json::from_slice(&std::fs::read(folder.0.join("demo.json")).unwrap()).unwrap();
            (done, report)
        };
        let (done, report) = check("MIT");
        assert_eq!((done, &report["scan"]["mod_id"]), (Answer::Done(Overall::NeedsAPerson), &json!("demo")));
        let (done, report) = check("LicenseRef-All-Rights-Reserved");
        assert_eq!((done, &report["scan"]), (Answer::Done(Overall::CantPort), &Value::Null));
    }
}
