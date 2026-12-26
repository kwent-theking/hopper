//! Checking a mod straight from Modrinth: its license first, then its newest Fabric jar (or
//! NeoForge jar, for a mod with no Fabric one) when the license allows porting. Behind the
//! `modrinth` feature (it needs the network).

use crate::jars::{CANT_SAVE, Jars};
use crate::library::Library;
use crate::limits::Limits;
use crate::remote::Remote;
use std::io::{ErrorKind, Read};
use std::ops::Range;

pub use crate::mod_page::*;
#[cfg(test)]
use crate::mod_page::{no_version, pick};

const USER_AGENT: &str = concat!("hopper-rust/hopper/", env!("CARGO_PKG_VERSION"), " (github.com/hopper-rust/hopper)");

static AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
    ureq::AgentBuilder::new()
        .user_agent(USER_AGENT)
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(60))
        .build()
});

fn get(url: &str) -> Result<ureq::Response, String> {
    AGENT.get(url).call().map_err(|e| match e {
        ureq::Error::Status(404, _) => {
            "This mod isn't on Modrinth. Check the name, or paste the link of its Modrinth page.".to_string()
        }
        ureq::Error::Status(code, _) => format!("Modrinth answered {code}"),
        _ => "couldn't reach Modrinth".to_string(),
    })
}

fn json(url: &str) -> Result<serde_json::Value, String> {
    let body = get(url)?.into_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

/// The project that has exactly this file, and the Minecraft versions the file is for. None only when Modrinth says it doesn't know the file;
/// no answer is an error. Modrinth gets the file's hash, never the file.
pub fn project_of(jar: &[u8]) -> Result<Option<(Project, Vec<String>)>, String> {
    let Some(version) = found(AGENT.get(&file_url(&sha512(jar))).call())? else { return Ok(None) };
    let id = version["project_id"].as_str().ok_or("Modrinth gave a version without its project")?;
    Ok(Some((read_project(&json(&project_url(id))?, id)?, games_of(&version))))
}

/// The project whose address is the mod id `id`, as most mods have it: a changed copy of a mod keeps
/// its id, but not its hash. It can also be another mod with the same name. No answer is an error.
pub fn project_named(id: &str) -> Result<Option<Project>, String> {
    let dashed = id.replace('_', "-");
    let mut names = vec![id];
    if dashed != id {
        names.push(&dashed);
    }
    for name in names.into_iter().filter(|n| slug(n) == Some(*n)) {
        let Some(answer) = found(AGENT.get(&project_url(name)).call())? else { continue };
        // Modrinth also answers to its own ids, which look like names; and not every project is a mod.
        let project = read_project(&answer, name).ok().filter(|p| p.slug.eq_ignore_ascii_case(name));
        if project.is_some() {
            return Ok(project);
        }
    }
    Ok(None)
}

pub(crate) fn sha512(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA512, bytes).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Modrinth's answer about a file: none for "not found" and nothing else, so a network problem
/// never passes for a file Modrinth doesn't know.
fn found(answer: Result<ureq::Response, ureq::Error>) -> Result<Option<serde_json::Value>, String> {
    let why = match answer {
        Ok(r) => return serde_json::from_str(&r.into_string().map_err(|e| e.to_string())?).map(Some).map_err(|e| e.to_string()),
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(ureq::Error::Status(code, _)) => format!("Modrinth answered {code}"),
        Err(_) => "couldn't reach Modrinth".to_string(),
    };
    Err(format!("{why}, so Hopper can't check whether this file is on it. Try again later."))
}

/// Checks `target` (a Modrinth link, slug or id), for Minecraft `game` when given. Jars larger
/// than `max_jar` bytes aren't downloaded.
pub fn check(library: &Library, target: &str, game: Option<&str>, max_jar: u64) -> Result<Checked, String> {
    fetch(library, target, game, max_jar, false).map(|f| f.checked)
}

/// What [`fetch`] got: the check, the project's license, and the jar when it was downloaded.
pub struct Fetched {
    pub checked: Checked,
    pub license: String,
    pub jar: Option<Vec<u8>>,
    /// The project's source code link, when it gives one.
    pub source_url: Option<String>,
    /// The hash of the whole jar: `jar` is only what Hopper reads of it.
    pub sha512: Option<String>,
}

/// [`check`], keeping the jar (for the generator); for a private port when `private` (see
/// [`crate::check_for`]).
pub fn fetch(library: &Library, target: &str, game: Option<&str>, max_jar: u64, private: bool) -> Result<Fetched, String> {
    match resolve(target, game, max_jar, private)? {
        Resolved::Stopped(checked, project) => {
            Ok(Fetched { checked: *checked, license: project.license, jar: None, source_url: project.source_url, sha512: None })
        }
        Resolved::Ready(project, version) => {
            let jar = download(&version, max_jar)?;
            let checked = report(library, &project, &version, &jar, private)?;
            Ok(Fetched {
                checked,
                license: project.license,
                jar: Some(jar),
                source_url: project.source_url,
                sha512: version.sha512,
            })
        }
    }
}

/// Looks `target` up on Modrinth: its project, and (when the license allows porting) its newest
/// Fabric or NeoForge version for Minecraft `game`. Two small requests; nothing is downloaded.
/// `private` goes on past a license that allows a private port (see [`crate::check_for`]).
pub fn resolve(target: &str, game: Option<&str>, max_jar: u64, private: bool) -> Result<Resolved, String> {
    let slug = slug(target).ok_or("that isn't a Modrinth link or project name")?;
    if game.is_some_and(|g| !game_ok(g)) {
        return Err("that isn't a Minecraft version".into());
    }
    let p = json(&project_url(slug))?;
    let project = read_project(&p, slug)?;
    if let Some(checked) = stopped(&project, private) {
        return Ok(Resolved::Stopped(Box::new(checked), project));
    }
    let versions = json(&versions_url(&project, game))?;
    plan(&p, project, &versions, game, max_jar)
}

/// A version's jar from `jars`, else downloaded and kept there. The caller has checked the license.
pub fn download_once(version: &Version, max: u64, jars: &Jars) -> Result<Vec<u8>, String> {
    let sha512 = version.sha512.as_deref().unwrap_or_default();
    if let Some(jar) = jars.get(sha512) {
        return Ok(jar);
    }
    let jar = download(version, max)?;
    jars.put(sha512, &jar)?;
    Ok(jar)
}

/// A jar from this size on is read in parts: 2 of 100 mods have one, but they are half of all mods' bytes, and Hopper
/// needs a quarter of those. Smaller ones have more of what it reads, and come faster whole.
const IN_PARTS: u64 = 16 << 20;

/// Downloads what Hopper reads (see [`slim`]) of a version's jar, which is at most `max` bytes.
pub fn download(version: &Version, max: u64) -> Result<Vec<u8>, String> {
    if version.size >= IN_PARTS {
        let mut slow_down = false;
        let mut remote = Remote::new(version.size, |bytes| {
            part(version, bytes).unwrap_or_else(|error| {
                slow_down = matches!(error, ureq::Error::Status(429, _));
                None
            })
        });
        let jar = slim(&mut remote);
        if !remote.failed {
            return jar;
        }
        // Asking for all of it now would be the opposite of what Modrinth wants.
        if slow_down {
            return Err("Modrinth answered 429".into());
        }
    }
    download_whole(version, max)
}

/// These bytes of a version's jar. None when Modrinth gives anything else.
#[allow(clippy::result_large_err)]
fn part(version: &Version, bytes: Range<u64>) -> Result<Option<Vec<u8>>, ureq::Error> {
    let last = bytes.end - 1;
    let answer = AGENT.get(&version.file_url).set("Range", &format!("bytes={}-{last}", bytes.start)).call()?;
    let given = answer.header("Content-Range") == Some(&format!("bytes {}-{last}/{}", bytes.start, version.size));
    let mut part = Vec::new();
    let came = answer.into_reader().take(bytes.end - bytes.start).read_to_end(&mut part).is_ok();
    Ok((given && came).then_some(part))
}

/// The download goes to a temporary file, so a big mod full of textures and sounds never sits in memory whole.
fn download_whole(version: &Version, max: u64) -> Result<Vec<u8>, String> {
    let temp = TempFile::new()?;
    let mut file = std::fs::File::create(&temp.0).map_err(|e| format!("{CANT_SAVE} the download: {e}"))?;
    let written =
        std::io::copy(&mut get(&version.file_url)?.into_reader().take(max + 1), &mut file).map_err(|e| match e.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => format!("{CANT_SAVE} the download: {e}"),
            _ => format!("the download failed: {e}"),
        })?;
    if written > max {
        return Err(format!("{} is larger than Hopper downloads ({} MB)", version.file_name, max >> 20));
    }
    drop(file);
    let file = std::fs::File::open(&temp.0).map_err(|e| e.to_string())?;
    slim(std::io::BufReader::new(file))
}

/// A file in the temporary folder, deleted when dropped.
struct TempFile(std::path::PathBuf);

impl TempFile {
    fn new() -> Result<Self, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        Ok(Self(std::env::temp_dir().join(format!("hopper-{}-{nanos}-{n}.jar", std::process::id()))))
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// `https://github.com/owner/repo` (maybe with `.git` or a `/tree/...` path): owner and repo.
pub fn github_repo(url: &str) -> Option<(&str, &str)> {
    let rest = url.trim().strip_prefix("https://github.com/")?;
    let mut parts = rest.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?.trim_end_matches(".git"));
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(owner) && ok(repo)).then_some((owner, repo))
}

/// The folders of a multi-loader project that hold another loader's code than `loader`'s: a
/// Fabric port reads `common/` and `fabric/`, a NeoForge port `common/` and `neoforge/`.
fn other_loader_folder(segment: &str, loader: crate::meta::Loader) -> bool {
    use crate::meta::Loader;
    match loader {
        Loader::Fabric => matches!(segment, "forge" | "neoforge"),
        Loader::NeoForge => matches!(segment, "forge" | "fabric" | "quilt"),
    }
}

/// Java files larger than this aren't read.
const MAX_SOURCE: u64 = 1 << 20;

/// A branch or a tag of a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ref {
    pub name: String,
    pub tag: bool,
}

/// The branches and tags of a repository, and the name of its default branch.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Refs {
    pub default: String,
    pub all: Vec<Ref>,
}

/// The most a repository's list of branches and tags may take.
const MAX_REFS: u64 = 8 << 20;

/// Asks for them as `git ls-remote` does. None when there is no answer.
pub fn refs(source_url: &str) -> Option<Refs> {
    let (owner, repo) = github_repo(source_url)?;
    // Git's protocol, version 2: each line has its length in front, `0001` parts and `0000` ends them.
    let mut ask = String::new();
    for line in
        ["command=ls-refs\n", "\u{1}", "symrefs\n", "ref-prefix HEAD\n", "ref-prefix refs/heads/\n", "ref-prefix refs/tags/\n"]
    {
        ask += &if line == "\u{1}" { "0001".to_string() } else { format!("{:04x}{line}", line.len() + 4) };
    }
    let answer = AGENT
        .post(&format!("https://github.com/{owner}/{repo}.git/git-upload-pack"))
        .set("Content-Type", "application/x-git-upload-pack-request")
        .set("Git-Protocol", "version=2")
        .send_string(&(ask + "0000"))
        .ok()?;
    let mut bytes = Vec::new();
    answer.into_reader().take(MAX_REFS).read_to_end(&mut bytes).ok()?;
    Some(read_refs(&bytes))
}

/// Lines such as `<commit> refs/heads/main` and `<commit> HEAD symref-target:refs/heads/main`.
fn read_refs(mut bytes: &[u8]) -> Refs {
    let mut refs = Refs::default();
    while let Some((length, rest)) = bytes.split_at_checked(4) {
        let length = std::str::from_utf8(length).ok().and_then(|l| usize::from_str_radix(l, 16).ok());
        let Some((line, rest)) = length.filter(|l| *l > 4).and_then(|l| rest.split_at_checked(l - 4)) else { break };
        bytes = rest;
        let line = String::from_utf8_lossy(line);
        let mut words = line.split_whitespace().skip(1);
        let name = words.next().unwrap_or("");
        if name == "HEAD" {
            let branch = words.find_map(|w| w.strip_prefix("symref-target:refs/heads/"));
            refs.default = branch.unwrap_or("").to_string();
        } else if let Some((tag, name)) =
            name.strip_prefix("refs/heads/").map(|n| (false, n)).or(name.strip_prefix("refs/tags/").map(|n| (true, n)))
        {
            refs.all.push(Ref { name: name.to_string(), tag });
        }
    }
    refs
}

/// The Java files of a GitHub repository, as they are in `at` or else in its default branch: path and
/// text, without tests and without the folders of other loaders than `loader` in a multi-loader
/// project. At most `max` bytes are downloaded, and only the Java files are kept in memory.
pub fn java_sources(
    source_url: &str,
    at: Option<&Ref>,
    loader: crate::meta::Loader,
    max: u64,
) -> Result<Vec<(String, String)>, String> {
    let (owner, repo) = github_repo(source_url).ok_or("Hopper reads source code from GitHub only, for now")?;
    let at = at.map_or("HEAD".to_string(), |at| {
        let name: String = at.name.bytes().map(in_address).collect();
        format!("refs/{}/{name}", if at.tag { "tags" } else { "heads" })
    });
    let answer = AGENT.get(&format!("https://codeload.github.com/{owner}/{repo}/zip/{at}")).call().map_err(|e| match e {
        ureq::Error::Status(404, _) => "the repository the mod links isn't on GitHub".to_string(),
        ureq::Error::Status(code, _) => format!("couldn't download the source: GitHub answered {code}"),
        _ => "couldn't download the source: no answer from GitHub".to_string(),
    })?;
    java_files(answer.into_reader(), loader, max)
}

/// A byte of a branch's name, as an address has it.
fn in_address(byte: u8) -> String {
    match byte {
        b'/' | b'-' | b'_' | b'.' => char::from(byte).to_string(),
        _ if byte.is_ascii_alphanumeric() => char::from(byte).to_string(),
        _ => format!("%{byte:02X}"),
    }
}

/// The Java files of a repository's zip, read while it comes.
fn java_files(zip: impl Read, loader: crate::meta::Loader, max: u64) -> Result<Vec<(String, String)>, String> {
    let limits = Limits::default();
    let mut zip = zip.take(max);
    let mut out = Vec::new();
    loop {
        let entry = zip::read::read_zipfile_from_stream(&mut zip).map(|entry| {
            let mut entry = entry?;
            // Paths start with the `<repo>-<branch>/` folder.
            let name = entry.name().split_once('/').map_or("", |(_, rest)| rest).to_string();
            let skip = name.split('/').any(|seg| matches!(seg, "test" | "tests") || other_loader_folder(seg, loader));
            if name.ends_with(".java")
                && !skip
                && entry.size() <= MAX_SOURCE
                && let Some(text) = limits.unpack(&mut entry, MAX_SOURCE).ok().and_then(|t| String::from_utf8(t).ok())
            {
                out.push((name, text));
            }
            Some(())
        });
        if zip.limit() == 0 {
            return Err("the source is larger than Hopper downloads".into());
        }
        limits.check()?;
        if entry.map_err(|e| format!("can't read the source: {e}"))?.is_none() {
            return Ok(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{IN_PARTS, Version, download, github_repo, no_version, pick, settled, slim, slug};
    use std::io::{Read, Write};

    #[test]
    fn a_big_jar_isnt_asked_for_again_when_modrinth_says_slow_down() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let version = Version {
            id: String::new(),
            number: String::new(),
            file_name: "demo.jar".into(),
            file_url: format!("http://{}/demo.jar", server.local_addr().unwrap()),
            size: IN_PARTS,
            sha512: None,
            games: Vec::new(),
        };
        let asked = std::thread::spawn(move || {
            let mut asked = 0;
            for client in server.incoming() {
                let mut client = client.unwrap();
                let mut request = [0; 2048];
                let read = client.read(&mut request).unwrap();
                if request[..read].starts_with(b"stop") {
                    break;
                }
                asked += 1;
                client.write_all(b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
            asked
        });
        assert_eq!(download(&version, IN_PARTS).unwrap_err(), "Modrinth answered 429");
        let address = version.file_url.trim_start_matches("http://").trim_end_matches("/demo.jar");
        std::net::TcpStream::connect(address).unwrap().write_all(b"stop").unwrap();
        assert_eq!(asked.join().unwrap(), 1);
    }

    #[test]
    fn a_repositorys_branches_and_tags() {
        let lines = [
            "aa11 HEAD symref-target:refs/heads/26.4\n",
            "aa11 refs/heads/26.4\n",
            "bb22 refs/heads/dev/1.21\n",
            "cc33 refs/tags/v1.0+26.4\n",
            "dd44 refs/pull/7/head\n",
        ];
        let answer: String = lines.iter().map(|l| format!("{:04x}{l}", l.len() + 4)).collect();
        let refs = super::read_refs((answer.clone() + "0000").as_bytes());
        let names: Vec<_> = refs.all.iter().map(|r| (r.name.as_str(), r.tag)).collect();
        assert_eq!((refs.default.as_str(), names), ("26.4", vec![("26.4", false), ("dev/1.21", false), ("v1.0+26.4", true)]));
        // An answer that isn't one, or that stops early.
        for other in ["<html>not git</html>", "", "00", "0003", "ffffaa11 HEAD", "00é0"] {
            assert_eq!(super::read_refs(other.as_bytes()), super::Refs::default(), "{other}");
        }
        assert_eq!(super::read_refs(&answer.as_bytes()[..100]).default, "26.4");
        assert_eq!("dev/1.0+a b#".bytes().map(super::in_address).collect::<String>(), "dev/1.0%2Ba%20b%23");
    }

    #[test]
    fn keeps_only_the_java_files_of_a_repository() {
        use crate::meta::Loader::Fabric;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let deflate = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("demo-main/README.md", &b"# Demo"[..]),
            ("demo-main/src/main/java/demo/Main.java", b"class Main {}"),
            ("demo-main/src/main/resources/big.png", &[7; 9000]),
            ("demo-main/src/test/java/demo/MainTest.java", b"class MainTest {}"),
            ("demo-main/neoforge/src/main/java/demo/Neo.java", b"class Neo {}"),
            ("demo-main/src/main/java/demo/Last.java", b"class Last {}"),
        ] {
            z.start_file(name, deflate).unwrap();
            z.write_all(body).unwrap();
        }
        let zip = z.finish().unwrap().into_inner();
        let files = super::java_files(&zip[..], Fabric, 1 << 20).unwrap();
        let names: Vec<_> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["src/main/java/demo/Main.java", "src/main/java/demo/Last.java"]);
        assert_eq!(files[1].1, "class Last {}");
        assert_eq!(super::java_files(&zip[..], Fabric, 100).unwrap_err(), "the source is larger than Hopper downloads");
        assert!(super::java_files(&zip[..200], Fabric, 1 << 20).unwrap_err().starts_with("can't read the source"));
        assert!(super::java_files(&b"<html>"[..], Fabric, 1 << 20).is_err());
    }

    #[test]
    fn reads_the_ported_loaders_folders() {
        use crate::meta::Loader::*;
        assert!(super::other_loader_folder("neoforge", Fabric) && !super::other_loader_folder("fabric", Fabric));
        assert!(super::other_loader_folder("fabric", NeoForge) && !super::other_loader_folder("neoforge", NeoForge));
        assert!(!super::other_loader_folder("common", Fabric) && !super::other_loader_folder("common", NeoForge));
    }

    #[test]
    fn only_not_found_means_a_file_modrinth_doesnt_know() {
        let status = |code| ureq::Error::Status(code, ureq::Response::new(code, "x", "").unwrap());
        assert_eq!(super::found(Err(status(404))), Ok(None));
        for code in [401, 410, 429, 500, 503] {
            assert!(super::found(Err(status(code))).unwrap_err().contains(&code.to_string()));
        }
        // Nothing listens there: no answer at all.
        assert!(super::found(ureq::get("http://127.0.0.1:1/").call()).unwrap_err().contains("couldn't reach"));
        assert!(super::found(Ok(ureq::Response::new(200, "OK", "<html>").unwrap())).is_err());
        let version =
            super::found(Ok(ureq::Response::new(200, "OK", r#"{"project_id":"abc","game_versions":["26.2","26.3"]}"#).unwrap()));
        let version = version.unwrap().unwrap();
        assert_eq!(version["project_id"], "abc");
        assert_eq!(super::games_of(&version), ["26.2", "26.3"]);
        assert!(super::sha512(b"abc").starts_with("ddaf35a193617abacc417349ae204131"));
    }

    #[test]
    fn picks_fabric_then_neoforge() {
        let v: Vec<serde_json::Value> = serde_json::from_str(
            r#"[{"id":"n3","loaders":["neoforge"],"game_versions":["26.3"]},
                {"id":"f3","loaders":["fabric","quilt"],"game_versions":["26.2","26.3"]},
                {"id":"f1","loaders":["fabric"],"game_versions":["1.21.1"]}]"#,
        )
        .unwrap();
        // A Fabric file for the same Minecraft version wins over the newer NeoForge one...
        assert_eq!(pick(&v).unwrap()["id"], "f3");
        // ...but an old Fabric file doesn't.
        assert_eq!(pick(&[v[0].clone(), v[2].clone()]).unwrap()["id"], "n3");
        assert!(pick(&[]).is_none());
    }

    #[test]
    fn slims_a_jar_to_what_hopper_reads() {
        use std::io::{Read, Write};
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let deflate = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("fabric.mod.json", &b"{\"id\":\"demo\"}"[..]),
            ("com/demo/Demo.class", b"\xCA\xFE\xBA\xBE class bytes"),
            ("LICENSE", b"MIT"),
            ("assets/demo/lang/en_us.json", b"{}"),
            ("assets/demo/textures/big.png", &[7u8; 4096][..]),
            ("assets/demo/sounds/big.ogg", &[9u8; 4096][..]),
            ("META-INF/jars/library.jar", &[1u8; 4096][..]),
            ("META-INF/versions/9/module-info.class", b"skip"),
        ] {
            z.start_file(name, deflate).unwrap();
            z.write_all(body).unwrap();
        }
        let jar = z.finish().unwrap().into_inner();

        let small = slim(std::io::Cursor::new(&jar)).unwrap();
        let mut out = zip::ZipArchive::new(std::io::Cursor::new(&small)).unwrap();
        let mut names: Vec<String> = out.file_names().map(str::to_string).collect();
        names.sort();
        let want = [
            "LICENSE",
            "META-INF/jars/library.jar",
            "assets/demo/lang/en_us.json",
            "assets/demo/sounds/",
            "assets/demo/textures/",
            "com/demo/Demo.class",
            "fabric.mod.json",
        ];
        // Whatever else is kept needs another SLIM_VERSION, so that jars saved before aren't used.
        assert_eq!((super::SLIM_VERSION, names.as_slice()), (2, &want.map(String::from)[..]));
        // Kept entries read back unchanged; a bundled jar is only its name.
        let mut class = Vec::new();
        out.by_name("com/demo/Demo.class").unwrap().read_to_end(&mut class).unwrap();
        assert_eq!(class, b"\xCA\xFE\xBA\xBE class bytes");
        assert_eq!(out.by_name("META-INF/jars/library.jar").unwrap().size(), 0);
        assert!(small.len() < jar.len());
    }
    #[test]
    fn says_why_there_is_no_version() {
        // Fabric and NeoForge versions for older Minecraft: not "Forge only" (Cobblemon on 26.3).
        let other = no_version("Cobblemon", Some("26.3"), &["fabric", "forge", "neoforge"]);
        assert_eq!(
            other,
            "Cobblemon has no Fabric or NeoForge version for 26.3 on Modrinth (its Fabric and NeoForge versions are for other Minecraft versions)"
        );
        let forge = no_version("Old Mod", Some("26.3"), &["forge"]);
        assert!(forge.ends_with("(it has Forge versions only: Hopper reads Fabric and NeoForge mods)"), "{forge}");
        assert_eq!(no_version("Pack", None, &["datapack"]), "Pack has no Fabric or NeoForge version on Modrinth");
    }

    #[test]
    fn a_bulk_answer_is_put_in_the_order_of_a_projects_list() {
        let version =
            |id: &str, loaders: &[&str], date: &str| serde_json::json!({"id": id, "loaders": loaders, "date_published": date});
        let bulk = vec![
            version("oldest", &["fabric"], "2026-12-01T10:00:00Z"),
            version("newest", &["forge", "neoforge"], "2026-12-24T10:00:42.5Z"),
            version("forge", &["forge"], "2026-12-25T10:00:00Z"),
            version("older", &["fabric", "quilt"], "2026-12-24T10:00:42Z"),
        ];
        let ids: Vec<_> = super::as_listed(bulk).iter().map(|v| v["id"].as_str().unwrap().to_string()).collect();
        assert_eq!(ids, ["newest", "older", "oldest"]);
    }

    #[test]
    fn what_the_newest_uploads_settle_the_older_ones_dont_change() {
        // Every list of up to four versions of these kinds, newest first, and every start of it.
        let kinds = [("fabric", "26.3"), ("neoforge", "26.3"), ("fabric", "26.2"), ("neoforge", "26.2"), ("fabric", "26.4-rc-1")];
        let version = |id: usize, kind: usize| {
            let (loader, game) = kinds[kind];
            serde_json::json!({"id": id, "loaders": [loader], "game_versions": [game]})
        };
        let mut settled_early = 0;
        for count in 1..=4_usize {
            for mut code in 0..kinds.len().pow(count as u32) {
                let mut all = Vec::new();
                for id in 0..count {
                    all.push(version(id, code % kinds.len()));
                    code /= kinds.len();
                }
                let every = |key: &str| all.iter().flat_map(|v| v[key].as_array().unwrap().clone()).collect::<Vec<_>>();
                let project = serde_json::json!({"loaders": every("loaders"), "game_versions": every("game_versions")});
                for start in 1..=count {
                    if settled(&project, &all[..start]) {
                        assert_eq!(pick(&all[..start]), pick(&all), "{start} of {all:?}");
                        settled_early += usize::from(start < count);
                    }
                }
                assert!(settled(&project, &all) || pick(&all).unwrap()["loaders"][0] == "neoforge");
            }
        }
        assert!(settled_early > 100, "{settled_early}");
        assert!(!settled(&serde_json::json!({}), &[]));
    }

    #[test]
    fn picks_the_newest_minecraft_not_the_newest_upload() {
        let v: Vec<serde_json::Value> = serde_json::from_str(
            r#"[{"id":"back","loaders":["fabric"],"game_versions":["1.21.1"]},
                {"id":"snap","loaders":["fabric"],"game_versions":["26.4-snapshot-2"]},
                {"id":"new","loaders":["fabric"],"game_versions":["26.1.2","26.3"]},
                {"id":"old","loaders":["fabric"],"game_versions":["26.3"]},
                {"id":"n10","loaders":["neoforge"],"game_versions":["26.10"]}]"#,
        )
        .unwrap();
        // A backport uploaded last isn't the one to check; 26.3 beats 1.21.1, the newest upload for it wins.
        assert_eq!(pick(&v[..4]).unwrap()["id"], "new");
        // 26.10 is newer than 26.3 (numbers, not text).
        assert_eq!(pick(&v).unwrap()["id"], "n10");
    }

    #[test]
    fn reads_github_links() {
        assert_eq!(github_repo("https://github.com/TerminalMC/CommandKeys/"), Some(("TerminalMC", "CommandKeys")));
        assert_eq!(github_repo("https://github.com/a/b.git"), Some(("a", "b")));
        assert_eq!(github_repo("https://github.com/a/b/tree/main/x"), Some(("a", "b")));
        assert_eq!(github_repo("https://codeberg.org/a/b"), None);
        assert_eq!(github_repo("https://github.com/a/b?x"), None);
    }

    #[test]
    fn reads_links_and_names() {
        assert_eq!(slug("https://modrinth.com/mod/commandkeys"), Some("commandkeys"));
        assert_eq!(slug("https://modrinth.com/mod/commandkeys/versions?l=fabric"), Some("commandkeys"));
        assert_eq!(slug("modrinth.com/mod/sodium/"), Some("sodium"));
        assert_eq!(slug("sodium"), Some("sodium"));
        assert_eq!(slug("a/../b"), None);
        assert_eq!(slug("x y"), None);
        assert_eq!(slug(""), None);
    }
}
