"""The choices of gonder_oncesi.py. Nothing is built or run here."""
import time
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))
import gonder_oncesi as g


def test_a_document_runs_only_the_rule_tests():
    r = g.plan(["README.md", "docs/kararlar.md", "rehber/02-art.md", ".github/workflows/ci.yml"])
    assert r["python"] == set(g.ALWAYS) and not r["packages"] | r["rust_tests"] and not r["windows"] | r["curriculum"]


def test_nothing_changed_runs_nothing():
    assert g.steps(g.plan([]), g.KOK) == []


@pytest.mark.parametrize("files", [None, ["kediler/hanim/kedi.json"], ["kod/Cargo.lock"], ["something/new.txt"],
                                   ["README.md", ".gitignore"]])
def test_when_unsure_everything_runs(files):
    assert g.plan(files) == g.everything()


def test_one_rust_test_file_runs_alone():
    todo = g.steps(g.plan(["kod/kedi-core/tests/air.rs"]), g.KOK)
    assert [name for name, _, _ in todo] == ["Rust test files", "Python tests"]
    assert todo[0][1] == ["cargo", "test", "-p", "kedi-core", "--test", "air"]


def test_engine_code_runs_all_rust_tests_and_the_windows_check():
    r = g.plan(["kod/kedi-core/src/ball.rs", "kod/kedi-core/tests/ball.rs"])
    assert r["packages"] == set(g.PACKAGES) and r["windows"] and r["python"] == set(g.ALWAYS)
    assert [name for name, _, _ in g.steps(r, g.KOK)] == ["Engine speed", "Rust tests", "Windows type check", "Python tests"]
    assert g.plan(["kod/kedi-core/data/dil/en.json"])["python"] is None


def test_shells():
    r = g.plan(["kod/kedi-win/src/app.rs"])
    assert r["packages"] == {"kedi-win"} and r["rust_tests"] == {"dil"} and r["windows"]
    r = g.plan(["kod/android/app/src/main/java/A.kt"])
    assert not r["packages"] and r["rust_tests"] == {"dil"} and not r["windows"]


def test_python_tools():
    r = g.plan(["kod/araclar/test_boy.py"])
    assert r["python"] == {*g.ALWAYS, "kod/araclar/test_boy.py"} and not r["curriculum"]
    for f in ("kod/araclar/boy.py", "uretim/onayli/bal.pet.json", "rehber/mufredat.json"):
        r = g.plan([f])
        assert r["python"] is None and r["curriculum"] and not r["packages"], f


def test_changed_files_sees_commits_edits_and_new_files(tmp_path):
    def git(*a):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@local", "-c", "commit.gpgsign=false", *a],
                       cwd=tmp_path, check=True, capture_output=True)
    git("init", "-q")
    (tmp_path / "a").write_text("1")
    (tmp_path / "b").write_text("1")
    git("add", "-A")
    git("commit", "-qm", "one")
    assert g.changed_files(tmp_path) is None  # there is no origin/main
    git("update-ref", "refs/remotes/origin/main", "HEAD")
    (tmp_path / "a").write_text("2")
    git("commit", "-qam", "two")
    (tmp_path / "b").unlink()
    (tmp_path / "c").write_text("1")
    assert g.changed_files(tmp_path) == ["a", "b", "c"]


def test_slowest_files(monkeypatch):
    rust = g.rust_times("""     Running unittests src/lib.rs (target/debug/deps/kedi_core-0a1b)
test result: ok. 3 passed; 0 failed; finished in 0.50s
     Running tests/air.rs (target/debug/deps/air-0a1b)
test result: FAILED. 1 passed; 1 failed; finished in 2.00s
   Doc-tests kedi_core
test result: ok. 0 passed; 0 failed; finished in 9.00s
""")
    assert rust == {"src/lib.rs (kedi_core)": 0.5, "tests/air.rs": 2.0}
    py = g.python_times("""1.50s call     kod/araclar/test_a.py::test_x[1]
0.50s setup    kod/araclar/test_a.py::test_y
0.20s call     kod/araclar/test_b.py::test_z
""")
    assert py == {"test_a.py": 2.0, "test_b.py": 0.2}
    monkeypatch.setattr(g, "SLOW_FILE_SECONDS", 1)
    report = g.slow_report("Python", py)
    assert report[1].endswith("test_a.py") and [x for x in report if x.startswith("WARNING")] == [
        "WARNING: test_a.py takes 2 s, over the limit of 1 s"]


def test_a_step_that_hangs_is_stopped_with_everything_it_started():
    start = time.time()
    s = g.limited([sys.executable, "-c", "import subprocess, sys; print('busy', flush=True); subprocess.run(['sleep', '60'])"], 2)
    assert s.returncode == 1 and "stopped after 2 s" in s.stdout and "busy" in s.stdout
    assert time.time() - start < 10


def test_a_slow_engine_ends_the_run(capsys):
    todo = [(g.GATE, [sys.executable, "-c", "raise SystemExit(1)"], g.KOK), ("Later", [sys.executable, "-c", "print(1)"], g.KOK)]
    red, _ = g.run(todo, None, g.KOK)
    assert red == 1 and "Later" not in capsys.readouterr().out
