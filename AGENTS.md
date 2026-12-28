# For agents and contributors

Short map of the repository. Start with `README.md`, then `SKILL.md` if the task is making a pet.

- `kod/kedi-core`: platform neutral Rust engine (behaviour, ball physics, settings, panel layout, pet discovery in `pet.rs`). `cargo test -p kedi-core`.
- `kod/kedi-win`: Windows shell. Cannot be built on Linux; type-check with `gonder_oncesi.py`. The full Windows build runs in `release.yml`.
- `kod/kedi-mac`: macOS shell, a first trial. It is thin: `kedi-core/src/desk.rs` runs a whole screen without windows and is tested on Linux. `cargo check -p kedi-mac --target aarch64-apple-darwin` works on Linux; `mac.yml` builds the app, lets it run and keeps pictures of the screen.
- `kod/kedi-android` and `kod/android`: Android live wallpaper (Rust bridge and Kotlin shell).
- `kod/kedi-onizleme`: headless frame renderer, handy to try a pack without the desktop.
- `kod/araclar`: Python tools. `ikon_uret.py` makes the app icon. `new_pet.py` is the new-character wizard (`new`, `process`, `export`; templates in `rehber/turler/`). `kedi-core/src/karakter.rs` installs `.karakter` files at startup. `sheet_cikar.py` (generated sheet to frames), `paketle.py` (frames to runtime pack), `dogrula.py` (clip checks), `add_clip.py` (single clips for a pet without approved sheets), `gallery.py` (every clip on one page and as contact sheets, with what the numbers find odd: look at it before a release that brings new art), `prop_page.py` (art of a pet that touches an object: cyan stand-in, cut and contact check), `test_paketle.py` (`python3 -m pytest -q kod/araclar`). `even_run.py` gives a two-legged run the same body for both steps. `scene_pack.py` puts the drawn scenes listed in `uretim/scenes/scenes.json` into the packs.
- `uretim/onayli`: approved sheets and `<pet>.pet.json`. `uretim/promptlar`: prompts that made them.
- `kediler/<pet>`: generated packs. Do not edit by hand, run `paketle.py`.
- `rehber`: the guide and templates. `docs`: design notes and decisions (`docs/kararlar.md`).

When you change one thing, update the others in the same pull request. `test_tutarlilik.py` checks the rows marked "test".

| Change | Also update |
|---|---|
| New clip | the places of the hat in `kedi.json` (`rehber/04`, test), `rehber/mufredat.json`, `paketle.py`, `rehber/turler` and the tables in `rehber/02` and `rehber/06` (`new_pet.py templates`, test), `SURUM` in `kedi-android` if the shared pack changes |
| New built-in character | `.gitignore`, `README.md`, `README.tr.md`, `LICENSE-ART.md`, `NOTICE.md` (all test), release note |
| New character for download on Android | `TO_DOWNLOAD` in `kod/kedi-android/build.rs` (the release and its test follow) |
| New kind or wizard command | `rehber/08` and `SKILL.md` (test), `rehber/README.md` if the main way changes |
| New scene | `uretim/scenes/scenes.json`, its icon in `kod/araclar/scene_icons.py` and `kedi-core/src/scene_icons.rs` (test), the sheet `uretim/scenes/<page>_sheet.png`, release note |
| New action in the test menu | `kedi-core/src/dene.rs`; `tests/try_every_time.rs` presses every button on three screen widths and must see it play |
| New setting | `Panel` in `kedi-core/src/panel.rs`, `en.json`; `tests/panel.rs` checks that texts fit and that every control answers |
| New object | `kod/uretim/objeler`, `kedi-core/data/objeler`, UI texts in `en.json` |
| New feature a user can see | `README.md` and `README.tr.md`, `.github/surum-notu.md`, the guide chapter that covers it, `docs/kararlar.md` if it settles a choice |
| New rule or decision | this file and `docs/kararlar.md` |

Write a fact in one place and link to it from elsewhere.

Rules that matter:
- Write everything new in English: code, comments, tool messages, generated instructions, docs and commit messages. When you touch Turkish text nearby, translate it. The app stays bilingual, and the guide has no second language. A command or file name that people already use changes only as a planned step, and the old one keeps working (`new_pet.py` lists the old names in one place).
- Before every push run `python3 kod/araclar/gonder_oncesi.py` (clean copy, Rust, Python, curriculum, Windows type check). Red means do not push. It measures the speed of the engine first (`tests/speed.rs`) and stops there when it got slow; no step runs longer than its limit. While you work, `--quick` runs only what your changes can break; it does not replace the full run.
- New behaviour goes into `kedi-core`. Shells hold only what a platform forces on them (window, mouse, tray), because there are three of them.
- `README.md` and `README.tr.md` have the same layout. Change both; `test_sayfa.py` compares them. Images on that page come from `kod/araclar/vitrin.py`. Record them again when a character or a movement changes.
- Raising the version in `kod/kedi-win/Cargo.toml`, `kod/kedi-mac/Cargo.toml` or `versionName` in `kod/android/app/build.gradle.kts` publishes a release as soon as it reaches `main`.
- Lessons: at the end of every release or stage, without being asked, record what took two rounds of work. Order of preference: a tool or test, then a ready message, then one line in `rehber/11-lessons.md`.
- `rehber/mufredat.json` is the single list of clips: order, start pose, end pose, frames, timing. Add a clip there first. Check with `kod/araclar/mufredat.py denetle hanim refik --borc rehber/mufredat_borc.json`. Never add to the debt file just to make CI green; that needs an explicit decision by the owner.
- Art standard: `art_standard.py` holds the style text of every request and the check for new art (picture size, sharpness and outline against the pet's own approved clips). Do not write style sentences elsewhere. Art that fails is downloaded again in full size or redrawn, never let through.
- Never patch `kediler/` by hand. Corrections go into `duzeltme` in `<pet>.pet.json`; a test rebuilds the packs and compares every pixel.
- UI text is Turkish in the source and goes through `dil::t` / `dil::tf` (Rust) or `Dil.t` (Kotlin). The English lives in one file for all platforms: `kod/kedi-core/data/dil/en.json`. `tests/dil.rs` fails when a text is missing or does not fit.
- `rehber/turler/*.json` of the animals and the tables between `generated` markers in the guide come from `rehber/mufredat.json` (`new_pet.py templates`).
- The guide teaches one main way (`rehber/README.md`: one picture and one message per page). Other ways go into `rehber/08`.
- Pets are data. Never hard code a pet name in engine or shell code.
- The engine plays only the clips a pet has. Keep it that way.
- Never commit anything from `ozel/` (real photos and videos of the animals).
- `paketle.py` rebuilds packs from `uretim/onayli` and refuses to drop an existing clip. Run tools and tests on a copy if the folder sits on a flaky network drive.
- Art is CC BY-NC 4.0, code is MIT.
