"""Tests for how survey.py checks mods and what it keeps of a report: python scripts/test_survey.py"""
import json
import os
import pathlib
import sys
import tempfile
import time
import unittest
from unittest import mock

import survey
from survey import Checker, Modrinth, minecraft_versions, package, row_of, top_mods, trim

MOD = {"slug": "demo", "title": "Demo", "downloads": 5}


class RowOf(unittest.TestCase):
    def test_keeps_what_decided_the_verdict(self):
        report = {
            "verdict": "partial",
            "scan": {
                "loader": "fabric",
                "version": "1.2",
                "classes": 7,
                "mapped": [{"status": "direct"}, {"status": "partial"}, {"status": "partial"}],
                "unknown": [],
                "unknown_mixins": ["net.minecraft.A"],
                "requires": [{"id": "cloth-config", "known": True}, {"id": "puzzleslib", "known": False}],
                "other_code": [{"package": "net.caffeinemc.mods", "classes": ["net.caffeinemc.mods.A"]}],
            },
        }
        self.assertEqual(row_of(MOD, report), {
            **MOD, "verdict": "partial", "loader": "fabric", "unknown": 0, "error": None, "version": "1.2", "classes": 7,
            "direct": 1, "partial": 2, "unknown_mixins": 1, "needs": ["puzzleslib"], "uses": ["net.caffeinemc.mods"],
        })

    def test_a_mod_that_was_not_read_has_no_classes(self):
        for report in ({"verdict": "cant_port", "scan": None}, {"error": "timed out"}):
            self.assertNotIn("classes", row_of(MOD, report))
        self.assertEqual(row_of(MOD, {"error": "timed out"})["verdict"], "error")

    def test_a_read_mod_without_classes_still_says_so(self):
        self.assertEqual(row_of(MOD, {"verdict": "partial", "scan": {"classes": 0}})["classes"], 0)


class Package(unittest.TestCase):
    def test_is_the_first_three_names(self):
        self.assertEqual(package("net.caffeinemc.mods.sodium.api.Options"), "net.caffeinemc.mods")
        self.assertEqual(package("dev.ryanhcode.Sable$Part"), "dev.ryanhcode")
        self.assertEqual(package("Demo"), "Demo")


class Fake(Modrinth):
    """A Modrinth with these mods, each with its versions' ids (oldest first), and what it was asked for."""

    def __init__(self, mods):
        super().__init__()
        self.mods, self.asked = mods, []

    def get(self, path, **query):
        self.asked.append((path, query))
        if path == "/tag/game_version":
            return [{"version": v, "version_type": t} for v, t in (("26.3", "release"), ("26.4-rc-1", "snapshot"), ("1.21", "release"))]
        if path == "/search":
            hits = [{"project_id": f"id-{s}", "slug": s, "title": s, "downloads": i} for i, s in enumerate(self.mods)]
            return {"total_hits": len(hits), "hits": hits[query["offset"] : query["offset"] + query["limit"]]}
        ids = json.loads(query["ids"])
        if path == "/projects":
            return [{"id": f"id-{s}", "slug": s, "versions": v} for s, v in self.mods.items() if f"id-{s}" in ids]
        # In another order than asked, as Modrinth does.
        return [{"id": i} for i in sorted(ids)]


# A worker for the tests, which treats each mod as its slug says.
WORKER = """
import json, sys
for line in sys.stdin:
    job = json.loads(line)
    slug, versions = job["slug"], job.get("versions")
    if slug == "breaks":
        sys.exit(101)
    if slug == "hangs":
        sys.exit(124)
    if slug == "closed":
        answer = {"done": "cant_port"}
    elif slug == "full":
        answer = {"error": "this computer can't save demo.json: no space"}
    elif slug == "silent":
        answer = {"error": ""}
    elif slug == "odd":
        answer = ["odd"]
    elif slug == "garbled":
        print("not json", flush=True)
        continue
    elif slug == "unreachable":
        answer = {"error": "couldn't reach Modrinth"}
    elif versions is None or slug == "old" and not job["all"]:
        answer = {"needs": "versions"}
    else:
        with open(job["report"], "w") as f:
            json.dump([v["id"] for v in versions], f)
        answer = {"done": "easy"}
    print(json.dumps(answer), flush=True)
"""


class Checking(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        for name, value in {"RETRIES": (0,), "VERSIONS": (2, sys.maxsize), "print": lambda *_, **__: None}.items():
            patch = mock.patch.object(survey, name, value, create=True)
            patch.start()
            self.addCleanup(patch.stop)

    def check(self, mods, *more):
        """The reports of these mods, and what Modrinth was asked for."""
        modrinth = Fake(mods)
        checker = Checker([sys.executable, "-c", WORKER], 2, modrinth, self.folder)
        checker.run({"id": f"id-{slug}", "slug": slug} for slug in (*mods, *more))
        self.assertEqual((checker.done, checker.total), (len(mods) + len(more),) * 2)
        return {f.stem: json.loads(f.read_text()) for f in self.folder.iterdir()}, modrinth.asked

    def test_asks_for_as_little_as_each_mod_needs(self):
        reports, asked = self.check({"new": ["1", "2", "3"], "old": ["4", "5", "6"], "closed": ["7"]})
        self.assertEqual(reports, {"new": ["2", "3"], "old": ["4", "5", "6"]})
        self.assertEqual([path for path, _ in asked], ["/projects", "/versions", "/versions"])
        self.assertEqual([json.loads(q["ids"]) for _, q in asked[1:]], [["2", "3", "5", "6"], ["4", "5", "6"]])

    def test_a_mod_that_breaks_the_check_costs_only_itself(self):
        reports, _ = self.check({"a": ["1"], "breaks": ["2"], "b": ["3"], "hangs": ["4"], "c": ["5"]}, "gone")
        self.assertEqual({slug: r for slug, r in reports.items() if isinstance(r, list)}, {"a": ["1"], "b": ["3"], "c": ["5"]})
        self.assertEqual(reports["breaks"], {"error": "exit 101"})
        self.assertEqual(reports["hangs"], {"error": "timed out"})
        self.assertIn("isn't on Modrinth", reports["gone"]["error"])

    def test_a_failed_download_leaves_the_mod_for_the_next_run(self):
        (self.folder / "unreachable.json").write_text("{}")
        self.assertEqual(self.check({"unreachable": ["1"], "a": ["2"]})[0], {"a": ["2"]})

    def test_an_unexpected_answer_costs_only_its_mod(self):
        reports, _ = self.check({"a": ["1"], "odd": ["2"], "silent": ["3"], "garbled": ["4"], "b": ["5"]})
        self.assertEqual((reports["a"], reports["b"]), (["1"], ["5"]))
        self.assertNotIn("odd", reports)
        self.assertEqual(reports["silent"], {"error": "no reason given"})
        self.assertIn("can't be read", reports["garbled"]["error"])

    def test_a_lookup_that_fails_leaves_its_mods_for_the_next_run(self):
        for fails in ("projects", "versions"):
            with mock.patch.object(Fake, "bulk", lambda self, kind, ids: Modrinth.bulk(self, kind, ids) if kind != fails else 1 / 0):
                self.assertEqual(self.check({"a": ["1"], "b": ["2"]})[0], {})

    def test_a_full_disk_stops_the_run_and_blames_no_mod(self):
        with self.assertRaisesRegex(SystemExit, "no space"):
            self.check({"full": ["1"], **{f"m{i}": ["2"] for i in range(20)}})
        self.assertFalse((self.folder / "full.json").exists())


class Runs(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.modrinth = Fake({"a": [], "b": [], "c": []})

    def run_survey(self, *options, breaks=""):
        """The mods a run checks, and whether it asked Modrinth for the list. The check of `breaks` leaves no report."""
        checked = []
        self.modrinth.asked.clear()

        def run(checker, mods):
            for m in mods:
                checked.append(m["slug"])
                if m["slug"] != breaks:
                    checker.path(m["slug"]).write_text(json.dumps({"verdict": "easy"}))

        argv = ["survey.py", "--mods", "all", "--out", str(self.folder), "--jars", str(self.folder / "jars"), "--hopper", __file__, *options]
        with (mock.patch.object(survey, "Modrinth", lambda: self.modrinth), mock.patch.object(Checker, "run", run),
              mock.patch.object(survey.subprocess, "run", return_value=mock.Mock(returncode=0)),
              mock.patch.object(survey, "print", create=True), mock.patch.object(sys, "argv", argv)):
            survey.main()
        return checked, "/search" in [path for path, _ in self.modrinth.asked]

    def surveyed(self):
        return [m["slug"] for m in json.loads((self.folder / "survey.json").read_text())["mods"]]

    def test_goes_on_where_it_was(self):
        self.assertEqual(self.run_survey(breaks="b"), (["a", "b", "c"], True))
        self.assertEqual(self.surveyed(), ["c", "a"])
        self.assertEqual(self.run_survey("--summary-only"), ([], False))
        self.assertEqual(self.run_survey(), (["b"], False))
        # The most downloaded first.
        self.assertEqual(self.surveyed(), ["c", "b", "a"])
        self.assertEqual(self.run_survey("--fresh"), (["a", "b", "c"], True))
        self.assertEqual(self.run_survey("--scope", "all"), ([], True))

    def test_a_summary_keeps_the_list_as_it_was(self):
        self.run_survey("--scope", "client")
        before = (self.folder / "mods.json").read_text()
        self.assertEqual(self.run_survey("--summary-only", "--mods", "5"), ([], False))
        self.assertEqual((self.folder / "mods.json").read_text(), before)
        self.assertEqual(json.loads((self.folder / "survey.json").read_text())["scope"], "client")

    def test_lists_again_when_the_kept_list_is_half_written(self):
        (self.folder / "mods.json").write_text('{"scope": "client-on')
        self.assertEqual(self.run_survey(), (["a", "b", "c"], True))

    def test_lists_again_when_the_kept_list_is_of_an_older_script(self):
        old = {"scope": "client-only", "asked": "all", "game_versions": ["26.3"], "mods": [{"slug": "a", "title": "A", "downloads": 1}]}
        (self.folder / "mods.json").write_text(json.dumps(old))
        self.assertEqual(self.run_survey(), (["a", "b", "c"], True))


class Asking(unittest.TestCase):
    def test_lists_every_mod_once(self):
        modrinth = Fake({f"mod-{i}": [] for i in range(250)})
        self.assertEqual(minecraft_versions(modrinth), ["26.3"])
        mods = list(top_mods(modrinth, sys.maxsize, "client", ["26.3"]))
        self.assertEqual([m["slug"] for m in mods], [f"mod-{i}" for i in range(250)])
        self.assertEqual({q["index"] for path, q in modrinth.asked if path == "/search"}, {"newest"})
        self.assertEqual(len(list(top_mods(modrinth, 120, "client", ["26.3"]))), 120)

    def test_requests_are_spaced_and_wait_when_told_to_slow_down(self):
        modrinth, left = Modrinth(), []

        class Answer(mock.MagicMock):
            def read(self):
                left.append(time.monotonic())
                return b"[]"

        opened = mock.MagicMock()
        opened.__enter__.return_value = Answer()
        with mock.patch.object(survey, "REQUESTS_PER_MINUTE", 1200), mock.patch("urllib.request.urlopen", return_value=opened):
            for _ in range(3):
                modrinth.get("/projects")
            modrinth.resumes = time.monotonic() + 0.3
            modrinth.get("/projects")
        gaps = [b - a for a, b in zip(left, left[1:])]
        self.assertTrue(all(g > 0.04 for g in gaps) and gaps[2] > 0.25, gaps)


class Trim(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.jars = self.folder / "jars"

    def file(self, name, used, size=10):
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"x" * size)
        os.utime(path, (used, used))
        return path

    def left(self, files):
        return [f.exists() for f in files]

    def test_deletes_the_jars_not_used_for_the_longest(self):
        # The oldest is of an older Hopper.
        names = (f"1-26.3-26.3/{'0a' * 64}", f"2-26.4.1-26.3/{'1b' * 64}", f"2-26.4.1-26.3/{'2c' * 64}")
        files = [self.file(f"jars/{name}.jar", used) for used, name in enumerate(names)]
        trim(self.jars, 25)
        self.assertEqual(self.left(files), [False, True, True])

    def test_other_files_stay_and_dont_count(self):
        ours, name = "jars/1-26.4.1-26.3", "ab" * 64
        others = [self.file(f, 0, 1000) for f in (
            "jars/my-own-mod.jar",
            f"jars/{name}.jar",
            "jars/mods/my-own-mod.jar",
            f"jars/mods/{name}.jar",
            f"jars/mods/1-26.4.1-26.3/{name}.jar",
            f"{ours}/my-own-mod.jar",
            f"{ours}/mods/{name}.jar",
            f"{ours}/{name[1:]}.jar",
            f"{ours}/{name}0.jar",
            f"{ours}/{'g' * 128}.jar",
            f"{ours}/{'CD' * 64}.jar",
            f"{ours}/{name}.jar.txt",
            *(f"jars/{folder}/{name}.jar" for folder in ("1", "1-26.3", "x-26.3-26.3", "1-26.3-26.3-old", "1-26.3-26.3-26.3", "1-mods-26.3")),
        )]
        old, new = self.file(f"{ours}/{name}.jar", 1), self.file(f"{ours}/{'ef' * 64}.jar", 2)
        trim(self.jars, 25)
        self.assertEqual(self.left([old, new]), [True, True], "the other files don't count")
        trim(self.jars, 15)
        self.assertEqual(self.left([old, new]), [False, True])
        self.assertEqual([str(f) for f in others if not f.exists()], [])

    def test_links_are_left_alone(self):
        name = "ab" * 64
        elsewhere = self.file(f"elsewhere/{name}.jar", 0)
        links = [self.jars / "1-26.3-26.3", self.jars / f"1-26.4.1-26.3/{name}.jar"]
        links[1].parent.mkdir(parents=True)
        try:
            links[0].symlink_to(elsewhere.parent, target_is_directory=True)
            links[1].symlink_to(elsewhere)
        except OSError as e:
            self.skipTest(f"no links here: {e}")
        trim(self.jars, 0)
        self.assertEqual(self.left([elsewhere, *links]), [True] * 3)


if __name__ == "__main__":
    unittest.main()
