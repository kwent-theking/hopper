"""Runs Hopper's checker on the most downloaded Fabric and NeoForge client mods for Minecraft
26.x on Modrinth, and counts what the library doesn't know yet: which classes, members and mixin
targets come up in the most mods. Those are the library entries worth writing first.

    cargo build --release -p hopper-cli
    python scripts/survey.py [--mods 100 | --mods all] [--scope client-only | client | all] [--out survey] [--fresh]

--scope picks the mods: `client-only` (the default) runs on the client and not the server,
`client` also takes mods for both sides, `all` every Fabric and NeoForge mod for 26.x.
--mods all checks every one of them: thousands, in minutes, best on a server. The first time it
also downloads about 10 GB of jars.

Each mod's report is kept in <out>/reports/<slug>.json, so a second run only checks new mods
(--fresh checks them all again), and the list of mods in <out>/mods.json, so a stopped run
resumes where it was. --summary-only writes the summary from the reports so far, without
checking anything. The summary goes to <out>/README.md and <out>/survey.json.

What Hopper reads of each jar is kept in --jars, so checking a mod again only asks Modrinth
for its license and its newest file, and downloads that when it is a new one. These jars are
for this computer only: they never go in the repository or a release.
It is gentle with Modrinth: a few downloads at a time and at most 150 requests a minute, and
everything waits when Modrinth asks it to slow down."""
import argparse
import collections
import concurrent.futures
import datetime
import gzip
import http.client
import itertools
import json
import os
import pathlib
import queue
import re
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

root = pathlib.Path(__file__).resolve().parent.parent
API = "https://api.modrinth.com/v2"
USER_AGENT = "hopper-rust/hopper/survey (github.com/hopper-rust/hopper)"
# Names from these packages can get a library entry; others belong to a library mod
# (Cloth Config, Architectury...) the port would depend on.
MAPPABLE = ("net.minecraft.", "com.mojang.", "net.fabricmc.", "net.neoforged.")
# README.md lists at most this many mods, so a big survey's page stays readable.
MOD_TABLE = 500
SCOPE_WORDS = {"client-only": "client mods", "client": "mods that run on the client", "all": "mods"}


# Which mods each --scope takes, as Modrinth search facets.
SCOPES = {
    "client-only": [["client_side:required"], ["server_side:optional", "server_side:unsupported"]],
    "client": [["client_side:required", "client_side:optional"]],
    "all": [],
}
# Modrinth allows 300 a minute from one address, and Hopper's website may ask from the same one.
REQUESTS_PER_MINUTE = 150
# How many mods, or versions, one request asks for.
BULK = 900
# How many of a mod's newest versions to ask for, one after another until they settle which file to check: 3 do for
# nine mods of ten, and 30 for nearly all.
VERSIONS = (3, 30, sys.maxsize)
# The worker's exit code when a mod took too long.
TOO_LONG = 124
# How the worker's errors start when a download may work a moment later, and the seconds to wait before each new try.
PASSING = ("Modrinth answered 429", "Modrinth answered 5", "couldn't reach Modrinth", "the download failed")
RETRIES = (5, 30, 60)
# How the worker's errors start when this computer is at fault, usually its full disk: no mod can be checked then.
CANT_SAVE = "this computer can't save"
# The jars Hopper keeps, as `Jars` in core/src/jars.rs names them: `<SLIM_VERSION>-<Horizon's Minecraft>-<Sunrise's>`,
# such as `1-26.4.1-26.3`, and in it `<SHA-512>.jar`.
KEPT_JAR = re.compile(r"[0-9]+(-[0-9]+(\.[0-9]+)+){2}/[0-9a-f]{128}\.jar")


def write_whole(path, text):
    """Writes a file under another name until it is whole, so a run stopped halfway leaves no half of one."""
    part = path.with_name(path.name + ".part")
    part.write_text(text, encoding="utf-8", newline="\n")
    part.replace(path)


def saved_list(path):
    """The list of mods an earlier run kept. None when there is none that can be read."""
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (FileNotFoundError, ValueError):
        return None


class Modrinth:
    """Modrinth's answers. Whichever thread asks, requests leave evenly spaced, and when Modrinth asks to slow down
    everything waits."""

    def __init__(self):
        self.lock = threading.Lock()
        self.next = self.resumes = 0.0

    def slow_down(self, seconds):
        print(f"  Modrinth: waiting {seconds} s", flush=True)
        self.resumes = max(self.resumes, time.monotonic() + seconds)

    def wait(self):
        while (left := self.resumes - time.monotonic()) > 0:
            time.sleep(left)

    def get(self, path, **query):
        """The JSON answer, trying again when Modrinth asks to slow down or fails for a moment."""
        url = f"{API}{path}?{urllib.parse.urlencode(query)}" if query else f"{API}{path}"
        req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept-Encoding": "gzip"})
        for attempt in range(6):
            with self.lock:
                time.sleep(max(0, self.next - time.monotonic()))
                self.wait()
                self.next = time.monotonic() + 60 / REQUESTS_PER_MINUTE
            try:
                with urllib.request.urlopen(req, timeout=60) as r:
                    body = r.read()
                return json.loads(gzip.decompress(body) if r.headers.get("Content-Encoding") == "gzip" else body)
            except urllib.error.HTTPError as e:
                if e.code != 429 and e.code < 500 or attempt == 5:
                    raise
                if e.code == 429:
                    self.slow_down(int(e.headers.get("X-Ratelimit-Reset") or 0) or 60)
                    continue
            except (OSError, http.client.HTTPException):
                if attempt == 5:
                    raise
            print(f"  Modrinth: no answer, trying again in {30 * (attempt + 1)} s", flush=True)
            time.sleep(30 * (attempt + 1))

    def bulk(self, kind, ids):
        """These projects or versions by their id, without those Modrinth doesn't have: it leaves them out."""
        found = {}
        for i in range(0, len(ids), BULK):
            some = json.dumps(ids[i : i + BULK], separators=(",", ":"))
            found.update((x["id"], x) for x in self.get(f"/{kind}", ids=some, include_changelog="false"))
        return found


def minecraft_versions(modrinth):
    """The releases of 26.x."""
    tags = modrinth.get("/tag/game_version")
    return [v["version"] for v in tags if v["version"].startswith("26.") and v["version_type"] == "release"]


def top_mods(modrinth, count, scope, versions):
    """The most downloaded mods for these versions with a Fabric or NeoForge file, one after another as they are listed."""
    loaders = ["categories:fabric", "categories:neoforge"]
    facets = json.dumps([["project_type:mod"], *SCOPES[scope], loaders, [f"versions:{v}" for v in versions]])
    # All of them by age: that order stays while the pages are read, so no mod slips from one to another.
    order = "newest" if count == sys.maxsize else "downloads"

    def page(offset):
        return modrinth.get("/search", facets=facets, index=order, limit=min(100, count - offset), offset=offset)

    first = page(0)
    total = min(count, first["total_hits"])
    listed = 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for p in itertools.chain([first], pool.map(page, range(100, total, 100))):
            listed += len(p["hits"])
            for h in p["hits"]:
                yield {"id": h["project_id"], "slug": h["slug"], "title": h["title"], "downloads": h["downloads"]}
    if listed <= total - 100:
        sys.exit(f"Modrinth's search ended after {listed} of {total} mods")


class Worker:
    """A `hopper worker`, which checks one mod after another. One that breaks it or takes too long costs only that mod:
    the next gets a new worker."""

    def __init__(self, command):
        self.command, self.program = command, None

    def ask(self, job):
        if not self.program:
            low = {"creationflags": subprocess.BELOW_NORMAL_PRIORITY_CLASS} if sys.platform == "win32" else {}
            self.program = subprocess.Popen(self.command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8", **low)
        try:
            self.program.stdin.write(json.dumps(job) + "\n")
            self.program.stdin.flush()
            line = self.program.stdout.readline()
        except OSError:
            line = ""
        try:
            if line:
                return json.loads(line)
        except ValueError:
            self.stop()
            return {"error": "the worker's answer can't be read"}
        code = self.stop()
        return {"error": "timed out" if code == TOO_LONG else f"exit {code}"}

    def stop(self):
        """Ends the program, by ending what it reads. Its exit code."""
        program, self.program = self.program, None
        program.communicate()
        return program.returncode


class Checker:
    """Checks mods and writes their reports, `jobs` at a time."""

    def __init__(self, command, jobs, modrinth, reports):
        self.modrinth, self.reports = modrinth, reports
        self.pool = concurrent.futures.ThreadPoolExecutor(jobs)
        self.workers = queue.SimpleQueue()
        for _ in range(jobs):
            self.workers.put(Worker(command))
        self.lock, self.done, self.total = threading.Lock(), 0, 0
        # Why no mod can be checked anymore.
        self.broken = None

    def run(self, mods):
        """Checks these mods, the first while Modrinth still lists the last."""
        # Two groups of mods at once: the next is looked up while this one is checked.
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            try:
                mods, groups = iter(mods), []
                while not self.broken and (group := list(itertools.islice(mods, BULK))):
                    self.total += len(group)
                    groups.append(pool.submit(self.check, group))
                for group in groups:
                    group.result()
            except KeyboardInterrupt:
                # Now, not once the groups are done. The next run goes on from here.
                os._exit(130)
        self.pool.shutdown()
        while not self.workers.empty():
            worker = self.workers.get()
            if worker.program:
                worker.stop()
        if self.broken:
            sys.exit(f"Stopped: {self.broken}\nThe reports so far are kept: run it again to go on.")

    def path(self, slug):
        return self.reports / f"{slug}.json"

    def ask(self, job):
        """A worker's answer, trying again when a download may work a moment later."""
        worker = self.workers.get()
        try:
            for wait in (*RETRIES, None):
                self.modrinth.wait()
                answer = worker.ask(job)
                error = answer.get("error", "")
                if wait is None or not error.startswith(PASSING):
                    return answer
                if "429" in error:
                    self.modrinth.slow_down(60)
                time.sleep(wait)
        finally:
            self.workers.put(worker)

    def needs_more(self, job):
        """Checks a mod with what its job has. Whether that wasn't enough."""
        if self.broken:
            return False
        try:
            return self.checked(job)
        except OSError as e:
            self.broken = f"{CANT_SAVE} or start what it needs: {e}"
        except Exception as e:
            self.left(job["slug"], f"{type(e).__name__}: {e}")
        return False

    def checked(self, job):
        answer = self.ask(job)
        if answer.get("error", "").startswith(CANT_SAVE):
            self.broken = answer["error"]
        elif "error" in answer:
            # Its last line says the most, and fits in a table.
            self.failed(job["slug"], (answer["error"].splitlines() or ["no reason given"])[-1])
        elif "done" in answer:
            self.finished(job["slug"], answer["done"])
        return "needs" in answer

    def finished(self, slug, verdict):
        with self.lock:
            self.done += 1
            print(f"[{self.done}/{self.total}] {slug}: {verdict}", flush=True)

    def failed(self, slug, error):
        if error.startswith(PASSING):
            self.left(slug, error)
        else:
            write_whole(self.path(slug), json.dumps({"error": error}))
            self.finished(slug, error)

    def left(self, slug, why):
        """Not the mod's fault: no report, so that the next run checks it."""
        self.path(slug).unlink(missing_ok=True)
        self.finished(slug, f"left for the next run ({why})")

    def look_up(self, kind, ids, slugs):
        """Modrinth's answers about these ids. None when it gives none: then these mods are left for the next run."""
        try:
            return self.modrinth.bulk(kind, ids)
        except Exception as e:
            for slug in slugs:
                self.left(slug, f"no answer about its {kind}: {e}")

    def check(self, mods):
        """Looks these mods up together and checks each: its license first, then as many of its versions as it takes."""
        projects = self.look_up("projects", [m["id"] for m in mods], [m["slug"] for m in mods])
        if projects is None:
            return
        jobs = []
        for m in mods:
            if project := projects.get(m["id"]):
                jobs.append({"slug": m["slug"], "project": project, "report": str(self.path(m["slug"]))})
            else:
                self.failed(m["slug"], "This mod isn't on Modrinth. Check the name, or paste the link of its Modrinth page.")
        for newest in (None, *VERSIONS):
            if not jobs or self.broken:
                return
            if newest:
                # Modrinth lists a project's versions oldest first.
                wanted = {job["slug"]: job["project"]["versions"][-newest:] for job in jobs}
                versions = self.look_up("versions", list(itertools.chain(*wanted.values())), list(wanted))
                if versions is None:
                    return
                for job in jobs:
                    ids = wanted[job["slug"]]
                    job["versions"] = [versions[i] for i in ids if i in versions]
                    job["all"] = len(ids) == len(job["project"]["versions"])
            more = list(self.pool.map(self.needs_more, jobs))
            jobs = [job for job, needed in zip(jobs, more) if needed]


def kept_jars(jars):
    """The jars Hopper keeps in this folder, also those of an older Hopper. Whatever else is there isn't Hopper's."""
    for f in jars.glob("*/*.jar"):
        if KEPT_JAR.fullmatch(f"{f.parent.name}/{f.name}") and not f.parent.is_symlink() and not f.is_symlink() and f.is_file():
            yield f


def trim(jars, limit):
    """Keeps Hopper's jars under `limit` bytes together: the ones used last stay."""
    kept = 0
    for time_used, size, path in sorted(((s.st_mtime, s.st_size, f) for f in kept_jars(jars) for s in [f.stat()]), reverse=True):
        kept += size
        if kept > limit:
            path.unlink()


def row_of(mod, report):
    """What survey.json keeps of a mod's report: the verdict and what decided it. A number that is 0
    and an empty list are left out, to keep the file small; `classes` is there when the mod was read."""
    scan = report.get("scan") or {}
    row = {
        **mod,
        "verdict": report.get("verdict") or "error",
        "loader": scan.get("loader"),
        "unknown": len(scan.get("unknown", [])),
        "error": report.get("error"),
    }
    if not scan:
        return row
    found = collections.Counter(m["status"] for m in scan.get("mapped", []))
    more = {
        "direct": found["direct"],
        "partial": found["partial"],
        "missing": found["missing"],
        "unknown_mixins": len(scan.get("unknown_mixins", [])),
        # The mods it requires that Hopper doesn't know, and the packages of the code Hopper didn't read.
        "needs": [q["id"] for q in scan.get("requires", []) if not q["known"]],
        "uses": [o["package"] for o in scan.get("other_code", [])],
    }
    return {**row, "version": scan.get("version"), "classes": scan.get("classes", 0), **{k: v for k, v in more.items() if v}}


def package(cls):
    """The package a class is counted under, as Hopper's report names them: its first three names."""
    names = list(itertools.takewhile(lambda n: not n[:1].isupper(), cls.split(".")))[:3]
    return ".".join(names) or cls


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--mods", default="100", help="how many mods, or `all`")
    ap.add_argument("--scope", choices=list(SCOPES), default="client-only")
    ap.add_argument("--out", default="survey")
    ap.add_argument("--fresh", action="store_true")
    ap.add_argument("--summary-only", action="store_true", help="write the summary from the reports so far")
    ap.add_argument("--jobs", type=int, default=4, help="how many mods to download and check at a time")
    ap.add_argument("--pause", type=float, help="does nothing anymore: the requests to Modrinth are always spaced out")
    ap.add_argument("--jars", default=str(root / "jars"), help="the folder for the jars it keeps")
    ap.add_argument("--jars-limit", type=float, default=20, help="the most gigabytes of jars to keep; files in that folder that aren't Hopper's don't count and stay")
    ap.add_argument("--library", help="the library folder (default: the one next to hopper, or ./library)")
    ap.add_argument("--compare", help="an earlier survey.json: the report shows the verdicts before and after")
    ap.add_argument("--hopper", default=str(root / "target" / "release" / ("hopper.exe" if sys.platform == "win32" else "hopper")))
    a = ap.parse_args()
    # Absolute: a bare `./hopper` would be looked up on PATH when it's run.
    exe = pathlib.Path(a.hopper).resolve()
    if not exe.exists() and not a.summary_only:
        sys.exit(f"{exe} not found: run `cargo build --release -p hopper-cli` first")
    count = sys.maxsize if a.mods == "all" else int(a.mods)
    out = pathlib.Path(a.out)
    reports = out / "reports"
    reports.mkdir(parents=True, exist_ok=True)

    modrinth = Modrinth()
    listed = out / "mods.json"
    saved = saved_list(listed)
    same = saved and (saved.get("scope"), saved.get("asked")) == (a.scope, a.mods) and all("id" in m for m in saved["mods"])
    if saved and (a.summary_only or same and not a.fresh):
        versions, listing = saved["game_versions"], saved["mods"]
        # A summary is of the mods that were checked, whatever the options say now.
        a.scope, a.mods = saved["scope"], saved["asked"]
    else:
        versions = minecraft_versions(modrinth)
        listing = top_mods(modrinth, count, a.scope, versions)
    found = {}

    def todo():
        """The mods without a report."""
        for m in listing:
            found[m["slug"]] = m
            if a.fresh or not (reports / f"{m['slug']}.json").exists():
                yield m
        # The list is kept, so a stopped run resumes on the same one.
        mods = sorted(found.values(), key=lambda m: -m["downloads"])
        write_whole(listed, json.dumps({"scope": a.scope, "asked": a.mods, "game_versions": versions, "mods": mods}))
        print(f"{len(mods)} mods ({a.scope}) for Minecraft {', '.join(versions)}", flush=True)

    if a.summary_only:
        list(todo())
    else:
        if hasattr(os, "nice"):
            os.nice(10)
        command = [str(exe), "worker", a.jars] + ([a.library] if a.library else [])
        if subprocess.run(command, stdin=subprocess.DEVNULL).returncode:
            sys.exit("`hopper worker` doesn't start")
        Checker(command, a.jobs, modrinth, reports).run(todo())
        trim(pathlib.Path(a.jars), a.jars_limit * 1e9)
    mods = sorted(found.values(), key=lambda m: -m["downloads"])
    # With --summary-only, only the mods checked so far.
    asked, mods = len(mods), [m for m in mods if (reports / f"{m['slug']}.json").exists()]
    if len(mods) < asked:
        print(f"{asked - len(mods)} mods have no report yet: run it again to check them", flush=True)

    verdicts = collections.Counter()
    classes = collections.defaultdict(set)  # class -> mods using it
    members = collections.defaultdict(set)  # Class#member -> mods
    mixins = collections.defaultdict(set)  # mixin target -> mods
    required = collections.defaultdict(set)  # id of a mod the library doesn't map -> mods requiring it
    others = collections.defaultdict(set)  # package of another mod or a library -> mods using it
    missing = collections.defaultdict(set)  # library entry with no API yet -> mods
    rows = []
    for m in mods:
        r = json.loads((reports / f"{m['slug']}.json").read_text(encoding="utf-8"))
        row = row_of({k: m[k] for k in ("slug", "title", "downloads")}, r)
        rows.append(row)
        verdicts[row["verdict"]] += 1
        scan = r.get("scan") or {}
        for u in scan.get("unknown", []):
            classes[u["class"]].add(m["slug"])
            if not u["class"].startswith(MAPPABLE):
                others[package(u["class"])].add(m["slug"])
            # `mod$name`: added by the mod's own mixin, not Minecraft's.
            for name in (n for n in u.get("members", []) if "$" not in n):
                members[f"{u['class']}#{name.split('(')[0]}"].add(m["slug"])
        for t in scan.get("unknown_mixins", []):
            mixins[t].add(m["slug"])
        for name in row.get("uses", []):
            others[name].add(m["slug"])
        for name in row.get("needs", []):
            required[name].add(m["slug"])
        for entry in scan.get("mapped", []):
            if entry["status"] == "missing":
                missing[entry["entry"]].add(m["slug"])

    def ranked(d, mappable_only=False):
        items = [(k, len(v)) for k, v in d.items() if not mappable_only or k.startswith(MAPPABLE)]
        return sorted(items, key=lambda kv: (-kv[1], kv[0]))

    summary = {
        "date": datetime.date.today().isoformat(),
        "scope": a.scope,
        "game_versions": versions,
        "mods": rows,
        "verdicts": dict(verdicts),
        # The top of each list: the long tail of names one mod uses stays in reports/.
        "unknown_classes": ranked(classes)[:300],
        "unknown_members": ranked(members)[:300],
        "unknown_mixins": ranked(mixins)[:300],
        "missing_apis": ranked(missing)[:300],
        "required_mods": ranked(required)[:300],
        "other_code": ranked(others)[:300],
    }
    write_whole(out / "survey.json", json.dumps(summary, indent=1))

    names = {"fully_portable": "fully portable with Hopper", "easy": "easy", "partial": "partial", "needs_a_person": "hard", "cant_port": "can't port (license)", "error": "error"}
    lines = [
        "# Library survey",
        "",
        f"Hopper's checker run on the {len(mods)} most downloaded Fabric and NeoForge {SCOPE_WORDS[a.scope]} for Minecraft 26.x on Modrinth, on {summary['date']}, by `scripts/survey.py`. It counts the names the library doesn't know yet in the mods Hopper may port, so the entries worth writing first are at the top.",
        "",
        "## Verdicts",
        "",
        "| Verdict | Mods |",
        "| --- | --- |",
        *[f"| {names.get(k, k)} | {v} |" for k, v in sorted(verdicts.items(), key=lambda kv: -kv[1])],
        "",
    ]
    if a.compare:
        before = json.loads(pathlib.Path(a.compare).read_text(encoding="utf-8"))
        was = {m["slug"]: m for m in before["mods"]}
        order = ["fully_portable", "easy", "partial", "needs_a_person", "cant_port", "error"]
        lines += [
            f"## Before and after (since {before['date']})",
            "",
            "| Verdict | Before | After |",
            "| --- | --- | --- |",
            *[f"| {names.get(k, k)} | {before['verdicts'].get(k, 0)} | {verdicts.get(k, 0)} |" for k in order if before["verdicts"].get(k) or verdicts.get(k)],
            "",
        ]
        moved = [(r, was[r["slug"]]) for r in rows if r["slug"] in was and was[r["slug"]]["verdict"] != r["verdict"]]
        if moved:
            lines += ["Mods whose verdict changed:", ""]
            lines += [f"- [{r['title']}](https://modrinth.com/mod/{r['slug']}): {names.get(w['verdict'], w['verdict'])} → {names.get(r['verdict'], r['verdict'])}" for r, w in moved]
            lines.append("")
        fewer = sum(max(0, was[r["slug"]]["unknown"] - r["unknown"]) for r in rows if r["slug"] in was)
        lines += [f"Unknown classes across all mods: {sum(m['unknown'] for m in before['mods'])} before, {sum(r['unknown'] for r in rows)} after ({fewer} fewer).", ""]
    lines += [
        "## Unknown Minecraft, Fabric and NeoForge classes",
        "",
        "In how many mods each one comes up, with its members used most.",
        "",
        "| Class | Mods | Members used most |",
        "| --- | --- | --- |",
    ]
    for cls, n in ranked(classes, True)[:60]:
        top = [f"`{k.split('#', 1)[1]}` ({len(v)})" for k, v in sorted(members.items(), key=lambda kv: -len(kv[1])) if k.startswith(cls + "#")][:6]
        lines.append(f"| `{cls}` | {n} | {', '.join(top)} |")
    lines += ["", "## Unknown mixin targets", "", "| Target | Mods |", "| --- | --- |"]
    lines += [f"| `{t}` | {n} |" for t, n in ranked(mixins, True)[:30]]
    lines += ["", "## Library mods the ports would depend on", "", "Packages of code from other mods and libraries (config libraries, APIs), by how many mods use them.", "", "| Package | Mods |", "| --- | --- |"]
    lines += [f"| `{p}` | {n} |" for p, n in ranked(others)[:40]]
    if required:
        lines += ["", "## Other mods they require", "", "Mods the library doesn't map yet, by their id and how many mods can't run without them.", "", "| Mod id | Mods |", "| --- | --- |"]
        lines += [f"| `{q}` | {n} |" for q, n in ranked(required)[:40]]
    lines += ["", "## Mapped, but no Horizon API yet", "", "| Library entry | Mods |", "| --- | --- |"]
    lines += [f"| `{e}` | {n} |" for e, n in ranked(missing)[:20]]
    lines += ["", "## Mods", ""]
    if len(rows) > MOD_TABLE:
        lines += [f"The {MOD_TABLE} most downloaded; all {len(rows):,} are in `survey.json`.", ""]
    lines += ["| Mod | Downloads | Loader | Verdict | Unknown names |", "| --- | --- | --- | --- | --- |"]
    for r in rows[:MOD_TABLE]:
        verdict = names.get(r["verdict"], r["verdict"]) + (f": {r['error']}" if r["error"] else "")
        lines.append(f"| [{r['title']}](https://modrinth.com/mod/{r['slug']}) | {r['downloads']:,} | {r['loader'] or ''} | {verdict} | {r['unknown'] + r.get('unknown_mixins', 0)} |")
    write_whole(out / "README.md", "\n".join(lines) + "\n")
    print(f"Wrote {out / 'README.md'}: " + ", ".join(f"{v} {names.get(k, k)}" for k, v in verdicts.items()))


if __name__ == "__main__":
    main()
