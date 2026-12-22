# My Fellows

*Kedi Masaüstü: desktop pets*

> Put **your own pet** on your desktop as pixel art. Hanım and Refik, my two cats, are the worked example.

*Türkçe: [README.tr.md](README.tr.md)*

<p>
<img src="docs/img/Hanim_oturma_onizleme_acik.gif" width="192" alt="Hanım sitting">
<img src="docs/img/Refik_oturma_onizleme_acik.gif" width="192" alt="Refik sitting">
</p>

This is a small desktop pet app and a guide to making your own. You turn photos of **your** animal (cat, dog, rabbit, anything with four legs and some patience) into pixel art animation strips with an image generator, run one packaging script, and the pet walks along the bottom of your screen, sits, naps and plays with your cursor and a toy ball. The engine is generic: it plays every pet folder it finds and only the clips each pet has, so a first pet needs just two clips.

Hanım and Refik are included as complete examples, with every prompt, tool and decision, so you can see what a finished pet looks like.

**Start here: [rehber/](rehber/README.md), the guide to making your own pet.**

## Download and run (Windows 10/11, 64-bit)

1. Download the latest `KediMasaustu-...-windows-x64.zip` from [Releases](https://github.com/etiyar/My-fellows/releases/latest).
2. Extract it first (right click, Extract All).
3. Double-click `KediMasaustu.exe`. Hanım and Refik walk along your taskbar; settings are in the tray icon.

No installer or extra runtime needed. The exe is not code-signed, so if Windows shows "Windows protected your PC", click More info, then Run anyway.

## In action

Recorded from the real app on a Windows desktop (the cats walk along the top of the taskbar).

| Stalk and pounce | Playing with the ball |
|:--:|:--:|
| <img src="docs/img/demo_stalk_pounce.gif" width="420"> | <img src="docs/img/demo_ball.gif" width="320"> |
| Refik spots the cursor, creeps towards it and pounces. | A dropped ball gets noticed. Refik walks over and bats it. |

| Together | Stretching |
|:--:|:--:|
| <img src="docs/img/demo_together.gif" width="350"> | <img src="docs/img/demo_stretch.gif" width="350"> |
| Hanım rolls over and Refik comes to say hello. | Hanım has a good stretch. |

> **A note on Hanım.** The real Hanım is blind in her left eye. That is deliberate and not a drawing mistake: in the front-facing poses that eye is drawn shut, and when she faces right it is on the far side and not visible.

### The clips behind it

These are the animation clips the engine plays. Each one started as a generated sprite sheet and was cleaned up by hand and by script.

| Stalking | Pouncing | Batting a ball |
|---|---|---|
| <img src="docs/img/Refik_sinsi_yuruyus_sag_v2_acik.gif" width="150"> <img src="docs/img/Hanim_sinsi_yuruyus_sag_v1_acik.gif" width="150"> | <img src="docs/img/Refik_atlama_sag_v1_acik.gif" width="150"> <img src="docs/img/Hanim_atlama_sag_v1_acik.gif" width="150"> | <img src="docs/img/Refik_top_vurus_sag_v1_acik.gif" width="150"> <img src="docs/img/Hanim_top_vurus_sag_v1_acik.gif" width="150"> |

| Running | Swatting | Yawning | Sleeping |
|---|---|---|---|
| <img src="docs/img/Refik_kosma_sag_v3_acik.gif" width="130"> <img src="docs/img/Hanim_kosma_sag_v2_acik.gif" width="130"> | <img src="docs/img/Hanim_pati_vurma_sag_v2_acik.gif" width="130"> | <img src="docs/img/Refik_esneme_sag_v1_acik.gif" width="130"> <img src="docs/img/Hanim_esneme_sag_v1_acik.gif" width="130"> | <img src="docs/img/Refik_uyku_kivrik_nefes_sag_v1_acik.gif" width="130"> |

## Features

- Any number of pets. Each has its own look, temperament and settings page, and can be switched off or on from the panel. Drop in a new pet folder and it appears.
- Idle behaviour: walking, sitting, blinking, stretching, yawning, rolling, falling asleep in several poses.
- Mouse play, all optional: petting, swatting at the cursor, stalking and pouncing.
- Pick a pet up with the left button, swing it, throw it or set it down. Weight, swing and fall follow real physics.
- A toy ball (a ball of yarn) you can pick up with the cursor and drop. The nearest cat runs over and bats it. Its size is adjustable.
- Placeable objects (bed, box, food and water bowls, scratching post, sun patch, butterfly). Cats eat, drink, scratch, nap in the bed or box, sunbathe and watch the butterfly. Move them in edit mode.
- Once at startup the app asks GitHub for the latest release version and shows a small notice if there is a newer one. Nothing is downloaded or installed, and it can be switched off in Settings.
- Settings panel and a tray menu. Every behaviour can be switched off or turned down, so it never gets annoying.
- Test mode that shortens the timers and writes a log, for developers.

## Status

Early alpha, and still being developed. The Windows shell works. Hunting and the toy ball are newly added and are being tuned, so expect rough edges. The guide and the generic pet loading are new too and have been tested on the two example cats only. For example, the left-facing clips are currently mirrored from the right-facing ones, which puts Hanım's blind eye on the wrong side. The core is platform neutral Rust, and a KDE Plasma shell is planned. Windows is the only platform at the moment.

## Run it (Windows)

1. Install Rust (`winget install Rustlang.Rustup`) and the Visual Studio C++ Build Tools.
2. Run `kod\build.bat`.
3. Start `kod\dagitim\KediMasaustu.exe`. Keep the `kediler` folder next to it.

Details: [kod/OKU_BENI.md](kod/OKU_BENI.md) (Turkish).

## How it is built

- `kod/kedi-core`: platform neutral engine. Behaviour state machine, ball physics, settings, panel layout, clip packs.
- `kod/kedi-win`: thin Windows shell (layered windows, tray, input).
- `kod/araclar/sheet_cikar.py`: cuts a generated sprite sheet into clean pixel frames.
- `kod/araclar/dogrula.py`: checks packed clips (edge contact, stray pixels, ground line, loop closure, mirrored left clips).
- `SKILL.md`: the guided, approval-at-every-step workflow for an AI assistant making a pet with you.
- `kod/araclar/paketle.py`: turns approved sprite sheets into runtime packs. Works for any pet, configured by `uretim/onayli/<pet>.pet.json`.
- `uretim/promptlar`: the image generator prompts and reference sheets that produced the animations.
- `uretim/onayli`: the approved sprite sheets.
- `kediler`: the packaged pets (here the two example cats).
- `rehber`: the guide to making your own pet, with templates.
- `docs`: design notes and the decisions behind them.

## Make your own pet

The short version: write a `pamuk.pet.json` (name, temperament, icon colours), make a look sheet and a few clips, run `python3 kod/araclar/sheet_cikar.py` on each generated sheet, then `python3 kod/araclar/paketle.py`, then start the app. The chapters are in [rehber/](rehber/README.md), with a [pet.json template](rehber/sablon/pet.json) and fill-in-the-brackets [prompts](rehber/sablon/prompt-klip.md). Not everything in the guide has been proven by a second person yet, so please open an issue if a step does not work for you.

## Licences and credits

**Thank you, DeskLoaf.** This project was inspired by [DeskLoaf](https://github.com/freakme83/deskloaf) by freakme83, a macOS desktop pet with a guided skill for making your own. Its idea of turning a pet's photos into a desktop companion, and of walking a person through it with approval at each step, shaped [SKILL.md](SKILL.md) and the checks in `kod/araclar/dogrula.py`. If you use a Mac, go and try it. No DeskLoaf code, text or artwork is included here.

- Code: [MIT](LICENSE).
- Cat artwork (`kediler/`, `uretim/onayli/`, `docs/img/`): [CC BY-NC 4.0](LICENSE-ART.md).
- The idea and the clip format started from [DeskLoaf](https://github.com/freakme83/deskloaf) (MIT). No DeskLoaf artwork is included. See [NOTICE.md](NOTICE.md).
- The animation sheets were generated with Google Gemini from my own reference art. Check the terms of the generator you use for your own work.
- Parts of the code and the docs were written with the help of an AI assistant (Claude). I directed the design, reviewed the results and tested everything on my own machine.
