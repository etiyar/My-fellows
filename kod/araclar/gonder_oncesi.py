#!/usr/bin/env python3
"""One command to run before you push: `python3 kod/araclar/gonder_oncesi.py`

It does what the GitHub check does, on a clean copy of the repository (only the files git would see).
It also type checks the Windows app on Linux. It shows only the error lines.
It installs missing Python packages, the Windows target and the C compiler by itself (Linux).
The full run also lists the slowest test files and warns about those over SLOW_FILE_SECONDS.

It does not run on for nothing: the speed of the engine is measured first, and a slow engine ends the run at once. Every
step says when it begins and is stopped when it takes longer than its limit (LIMIT_SECONDS).

`--quick` is for while you work, not for a push. It runs only what the changed files can break (compared
with origin/main, uncommitted and new files included), straight in the working tree, without a clean copy:

    changed                                  what runs
    kod/kedi-core/tests/<name>.rs            that Rust test file
    kod/kedi-core/** (else)                  Rust tests of kedi-core, kedi-win, kedi-android; Windows type check;
                                             data/** also all Python tests
    kod/kedi-win/**, kod/kedi-android/**     that package's tests, the text test (dil); Windows check for kedi-win
    kod/android/**                           the text test (dil), which reads the Kotlin files
    kod/araclar/test_<name>.py               that Python test
    kod/araclar/** (else)                    all Python tests, curriculum
    kediler/**                               everything
    uretim/**, kod/uretim/**, rehber data    all Python tests, curriculum
    docs, *.md, licences, .github/**         nothing more
    anything else, or git cannot say         everything

Any change also runs test_tutarlilik.py and test_sayfa.py, which check rules across the whole repository.
Whatever runs Python tests also checks that they left the packs unchanged.
"""
import argparse
import os
import re
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
HEDEF = "x86_64-pc-windows-gnu"
# The copy is always in the same place: tests embed the folder path at build time, so a moved copy would make an old binary look in the wrong place.
KOPYA = Path.home() / ".cache/myfellows-kopya"
SLOW_FILE_SECONDS = 60  # the full run warns about a test file that takes longer
GATE = "Engine speed"  # red: nothing else runs, every other test would be slow too
LIMIT_SECONDS = {"Rust tests": 900}  # building included
OTHER_LIMIT_SECONDS = 420
PACKAGES = ("kedi-core", "kedi-win", "kedi-android")
ALWAYS = ("kod/araclar/test_tutarlilik.py", "kod/araclar/test_sayfa.py")
PAKETLER = {"PIL": "pillow", "numpy": "numpy", "scipy": "scipy", "pytest": "pytest",
            "xdist": "pytest-xdist", "cv2": "opencv-python-headless"}


def calistir(komut, **k):
    return subprocess.run(komut, capture_output=True, text=True, errors="replace", **k)


def kur():
    eksik = [p for m, p in PAKETLER.items() if calistir([sys.executable, "-c", f"import {m}"]).returncode]
    if eksik:
        subprocess.run([sys.executable, "-m", "pip", "install", "-q", "--break-system-packages", *eksik], check=True)
    if HEDEF not in calistir(["rustup", "target", "list", "--installed"]).stdout:
        subprocess.run(["rustup", "target", "add", HEDEF], check=True)
    if not shutil.which("x86_64-w64-mingw32-gcc"):
        calistir(["apt-get", "update", "-qq"])
        subprocess.run(["apt-get", "install", "-y", "-qq", "gcc-mingw-w64-x86-64"], check=True, stdout=subprocess.DEVNULL)


def kopyala(hedef):
    liste = calistir(["git", "ls-files", "-z", "-co", "--exclude-standard"], cwd=KOK, check=True).stdout
    for ad in filter(None, liste.split("\0")):
        kaynak = KOK / ad
        if kaynak.is_file():  # skip a file that was deleted but not committed yet
            (hedef / ad).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(kaynak, hedef / ad)  # the date is renewed, so cargo does not reuse an old build
    git = ["git", "-c", "user.name=check", "-c", "user.email=check@local", "-c", "commit.gpgsign=false"]
    for a in (["init", "-q"], ["add", "-A", "-f"], ["commit", "-q", "--no-verify", "-m", "copy"]):
        calistir(git + a, cwd=hedef, check=True)


def changed_files(root=None):
    """Files that differ from where this branch left origin/main, new files included. None if git cannot say."""
    root = root or KOK
    base = calistir(["git", "merge-base", "origin/main", "HEAD"], cwd=root)
    if base.returncode:
        return None
    names = set()
    for command in (["git", "diff", "--name-only", "--no-renames", "-z", base.stdout.strip()],
                    ["git", "ls-files", "-z", "-o", "--exclude-standard"]):
        out = calistir(command, cwd=root)
        if out.returncode:
            return None
        names.update(filter(None, out.stdout.split("\0")))
    return sorted(names)


def everything():
    return {"packages": set(PACKAGES), "rust_tests": set(), "windows": True, "python": None, "curriculum": True}


def plan(files):
    """What the changed files can break (the table above). `python` is a set of test files, None means all."""
    if files is None:
        return everything()
    r = {"packages": set(), "rust_tests": set(), "windows": False, "python": set(ALWAYS) if files else set(), "curriculum": False}
    all_python = False
    for f in files:
        part = f.split("/")
        if re.fullmatch(r"kod/kedi-core/tests/\w+\.rs", f):
            if (KOK / f).exists():
                r["rust_tests"].add(part[-1][:-3])
        elif f.startswith("kod/kedi-core/"):
            r["packages"] |= set(PACKAGES)
            r["windows"] = True
            all_python = all_python or f.startswith("kod/kedi-core/data/")
        elif f.startswith(("kod/kedi-win/", "kod/kedi-android/")):
            r["packages"].add(part[1])
            r["rust_tests"].add("dil")
            r["windows"] = r["windows"] or part[1] == "kedi-win"
        elif f.startswith("kod/android/"):
            r["rust_tests"].add("dil")
        elif re.fullmatch(r"kod/araclar/test_\w+\.py", f):
            if (KOK / f).exists():
                r["python"].add(f)
        elif f.startswith(("kod/araclar/", "uretim/", "kod/uretim/", "rehber/")) and not f.endswith(".md"):
            all_python = r["curriculum"] = True
        elif f.endswith(".md") or f.startswith(("docs/", "rehber/", ".github/")) or part[-1].startswith("LICENSE"):
            pass
        else:  # kediler/ and whatever is not listed
            return everything()
    if all_python:
        r["python"] = None
    return r


def steps(r, root):
    """[(name, command, folder)] for a plan."""
    py, kod, out = sys.executable, root / "kod", []
    if "kedi-core" in r["packages"]:
        out.append((GATE, ["cargo", "test", "-p", "kedi-core", "--test", "speed"], kod))
    if r["packages"]:
        flags = [x for p in PACKAGES if p in r["packages"] for x in ("-p", p)]
        out.append(("Rust tests", ["cargo", "test", *flags], kod))
    tests = sorted(r["rust_tests"] if "kedi-core" not in r["packages"] else ())
    if tests:
        out.append(("Rust test files", ["cargo", "test", "-p", "kedi-core", *[x for t in tests for x in ("--test", t)]], kod))
    if r["windows"]:
        out.append(("Windows type check", ["cargo", "check", "-q", "-p", "kedi-win", "--target", HEDEF], kod))
    if r["python"] is None or r["python"]:
        files = ["kod/araclar"] if r["python"] is None else sorted(r["python"])
        out.append(("Python tests", [py, "-m", "pytest", "-q", "-n", "auto", "--durations=0", "--durations-min=0.05", *files], root))
    if r["curriculum"]:
        out.append(("Movement curriculum", [py, "kod/araclar/mufredat.py", "denetle", "hanim", "refik",
                                            "--borc", "rehber/mufredat_borc.json"], root))
    return out


def pack_state(root):
    """What differs from the last commit in the folders that tests must not touch."""
    paths = ["--", "kediler", "uretim"]
    return (calistir(["git", "diff", "--binary", "HEAD", *paths], cwd=root).stdout
            + calistir(["git", "ls-files", "-o", "--exclude-standard", *paths], cwd=root).stdout)


def rust_times(output):
    """{test file: seconds} from the output of `cargo test` (stdout and stderr together)."""
    times, name = {}, None
    for line in output.splitlines():
        m = re.match(r"\s*Running (?:unittests )?(\S+) \((.*)\)", line)
        if m:
            name = m[1].replace("\\", "/")
            if not name.startswith("tests/"):  # every package has a src/lib.rs
                name += f" ({Path(m[2]).stem.rsplit('-', 1)[0]})"
        m = re.match(r"test result: .*finished in ([\d.]+)s", line)
        if m and name:
            times[name] = times.get(name, 0) + float(m[1])
            name = None
    return times


def python_times(output):
    """{test file: seconds} from the `--durations` list of pytest: the sum over its tests, setup included."""
    times = {}
    for seconds, name in re.findall(r"^([\d.]+)s +(?:setup|call|teardown) +([^\s:]+)::", output, re.M):
        name = name.rsplit("/", 1)[-1]
        times[name] = times.get(name, 0) + float(seconds)
    return times


def slow_report(language, times):
    if not times:
        return []
    slowest = sorted(times.items(), key=lambda x: -x[1])
    lines = [f"Slowest {language} test files:"] + [f"  {s:7.1f} s  {name}" for name, s in slowest[:5]]
    return lines + [f"WARNING: {name} takes {s:.0f} s, over the limit of {SLOW_FILE_SECONDS} s"
                    for name, s in slowest if s > SLOW_FILE_SECONDS]


def ozet(cikti):
    satirlar = [s for s in cikti.splitlines() if not re.match(r"[\d.]+s +(setup|call|teardown) ", s)]
    onemli = [s for s in satirlar if s.startswith(("error", "FAILED", "E ", "KOD", "CIZIM", "BAK", "EKSIK", "thread "))
              or "panicked" in s or "-->" in s or s.endswith("FAILED")]
    return "\n".join(onemli[:40] or satirlar[-30:])


def limited(command, seconds, **k):
    """Runs a command with everything it starts, and stops all of it when the time is up."""
    p = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace",
                         start_new_session=True, **k)
    try:
        out, _ = p.communicate(timeout=seconds)
        return subprocess.CompletedProcess(command, p.returncode, out)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        out, _ = p.communicate()
        last = (out.strip().splitlines() or ["nothing"])[-1]
        return subprocess.CompletedProcess(command, 1, f"{out}\nerror: stopped after {seconds} s. The last line was: {last}")


def run(todo, env, root):
    """Runs the steps and prints one line for each. Returns the number of red ones and the slow file report."""
    red, report = 0, []
    before = pack_state(root) if any(name == "Python tests" for name, _, _ in todo) else None
    for name, command, folder in todo:
        start = time.time()
        # One pipe for both, so cargo's "Running <file>" line stays in front of that file's result.
        limit = LIMIT_SECONDS.get(name, OTHER_LIMIT_SECONDS)
        print(f"{'...':8} {name}, at most {limit} s", flush=True)
        s = limited(command, limit, cwd=folder, env=env)
        red += bool(s.returncode)
        print(f"{'RED' if s.returncode else 'green':8} {name} ({time.time() - start:.0f} s)", flush=True)
        if s.returncode:
            print(ozet(s.stdout))
            if name == GATE:
                print("The engine is slow or does not build. Nothing else was run.")
                break
        if name.startswith("Rust"):
            report += slow_report("Rust", rust_times(s.stdout))
        if name == "Python tests":
            report += slow_report("Python", python_times(s.stdout))
            same = pack_state(root) == before
            red += not same
            print(f"{'green' if same else 'RED':8} Tests left the packs unchanged", flush=True)
    return red, report


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--quick", action="store_true", help="only what the changed files can break, in the working tree. Not enough for a push")
    quick = ap.parse_args(argv).quick
    if quick:
        files = changed_files()
        todo = steps(plan(files), KOK)
        if not todo:
            print("Nothing differs from origin/main: nothing to run.")
            return 0
        print(f"Quick run for {'all files (git cannot list the changes)' if files is None else f'{len(files)} changed file(s)'}.")
        kur()
        # The own target folder of the working tree (or CARGO_TARGET_DIR), never the one of the clean copy:
        # test programs remember the folder they were built in.
        red, report = run(todo, dict(os.environ), KOK)
    else:
        kur()
        env = dict(os.environ, CARGO_TARGET_DIR=str(Path.home() / ".cache/myfellows-target"))
        d = KOPYA
        shutil.rmtree(d, ignore_errors=True)
        d.mkdir(parents=True)
        try:
            kopyala(d)
            red, report = run(steps(everything(), d), env, d)
        finally:
            shutil.rmtree(d, ignore_errors=True)
    print("\n".join(report))
    if red:
        print("Do not push: at least one step is red. Fix it and run this again.")
    else:
        print("Quick run green. Before a push, run this again without --quick." if quick else "All green.")
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
