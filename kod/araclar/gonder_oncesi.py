#!/usr/bin/env python3
"""One command to run before you push: `python3 kod/araclar/gonder_oncesi.py`

It does what the GitHub check does, on a clean copy of the repository (only the files git would see).
It also type checks the Windows app on Linux. It shows only the error lines.
It installs missing Python packages, the Windows target and the C compiler by itself (Linux).
"""
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
HEDEF = "x86_64-pc-windows-gnu"
# The copy is always in the same place: tests embed the folder path at build time, so a moved copy would make an old binary look in the wrong place.
KOPYA = Path.home() / ".cache/myfellows-kopya"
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


def ozet(cikti):
    satirlar = cikti.splitlines()
    onemli = [s for s in satirlar if s.startswith(("error", "FAILED", "E ", "KOD", "CIZIM", "BAK", "EKSIK", "thread "))
              or "panicked" in s or "-->" in s or s.endswith("FAILED")]
    return "\n".join(onemli[:40] or satirlar[-30:])


def main():
    kur()
    ortam = dict(os.environ, CARGO_TARGET_DIR=str(Path.home() / ".cache/myfellows-target"))
    py = sys.executable
    d = KOPYA
    shutil.rmtree(d, ignore_errors=True)
    d.mkdir(parents=True)
    try:
        kopyala(d)
        adimlar = [
            ("Rust tests", ["cargo", "test", "-q", "-p", "kedi-core", "-p", "kedi-win", "-p", "kedi-android"], d / "kod"),
            ("Windows type check", ["cargo", "check", "-q", "-p", "kedi-win", "--target", HEDEF], d / "kod"),
            ("Python tests", [py, "-m", "pytest", "-q", "-n", "auto", "kod/araclar"], d),
            ("Tests left the packs unchanged", ["git", "diff", "--exit-code", "--stat", "--", "kediler", "uretim"], d),
            ("Movement curriculum", [py, "kod/araclar/mufredat.py", "denetle", "hanim", "refik",
                                   "--borc", "rehber/mufredat_borc.json"], d),
        ]
        kirmizi = 0
        for ad, komut, yer in adimlar:
            bas = time.time()
            s = calistir(komut, cwd=yer, env=ortam)
            kirmizi += bool(s.returncode)
            print(f"{'RED' if s.returncode else 'green':8} {ad} ({time.time() - bas:.0f} s)", flush=True)
            if s.returncode:
                print(ozet(s.stdout + s.stderr))
    finally:
        shutil.rmtree(d, ignore_errors=True)
    print("Do not push: at least one step is red. Fix it and run this again." if kirmizi else "All green.")
    return 1 if kirmizi else 0


if __name__ == "__main__":
    sys.exit(main())
