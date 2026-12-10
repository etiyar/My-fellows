# My Fellows

*Kedi Masaüstü: desktop cats*

> Two real cats, Hanım and Refik, living on your desktop as pixel art.

*Türkçe: [README.tr.md](README.tr.md)*

<p>
<img src="docs/img/Hanim_oturma_onizleme_acik.gif" width="192" alt="Hanım sitting">
<img src="docs/img/Refik_oturma_onizleme_acik.gif" width="192" alt="Refik sitting">
</p>

This is a small desktop pet app. The cats walk along the bottom of your screen, sit, stretch, yawn, nap and play with your mouse cursor and a toy ball. It is also a **worked example of how to make your own pet from photos of your own animal**, using an image generator for the animation sheets and a small Rust engine for the behaviour. Every prompt, tool and decision is in this repository, so you can follow the same path with your own cat, dog or rabbit.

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

- Two cats with their own looks, moods and energy. You can make each one calmer or more active.
- Idle behaviour: walking, sitting, blinking, stretching, yawning, rolling, falling asleep in several poses.
- Mouse play, all optional: petting, swatting at the cursor, stalking and pouncing.
- A toy ball you can pick up with the cursor and drop. The nearest cat runs over and bats it.
- Settings panel and a tray menu. Every behaviour can be switched off or turned down, so it never gets annoying.
- Test mode that shortens the timers and writes a log, for developers.

## Status

Early alpha, and still being developed. The Windows shell works. Hunting and the toy ball are newly added and are being tuned, so expect rough edges. For example, the left-facing clips are currently mirrored from the right-facing ones, which puts Hanım's blind eye on the wrong side. The core is platform neutral Rust, and a KDE Plasma shell is planned. Windows is the only platform at the moment.

## Run it (Windows)

1. Install Rust (`winget install Rustlang.Rustup`) and the Visual Studio C++ Build Tools.
2. Run `kod\build.bat`.
3. Start `kod\dagitim\KediMasaustu.exe`. Keep the `kediler` folder next to it.

Details: [kod/OKU_BENI.md](kod/OKU_BENI.md) (Turkish).

## How it is built

- `kod/kedi-core`: platform neutral engine. Behaviour state machine, ball physics, settings, panel layout, clip packs.
- `kod/kedi-win`: thin Windows shell (layered windows, tray, input).
- `kod/araclar/paketle.py`: turns approved sprite sheets into runtime packs.
- `uretim/promptlar`: the image generator prompts and reference sheets that produced the animations.
- `uretim/onayli`: the approved sprite sheets.
- `kediler`: the packaged cats.
- `docs`: design notes and the decisions behind them.

## Make your own pet

The step by step guide is in [rehber/](rehber/). It covers the whole pipeline from photos to a running pet, including the mistakes I made.

## Licences and credits

- Code: [MIT](LICENSE).
- Cat artwork (`kediler/`, `uretim/onayli/`, `docs/img/`): [CC BY-NC 4.0](LICENSE-ART.md).
- The idea and the clip format started from [DeskLoaf](https://github.com/freakme83/deskloaf) (MIT). No DeskLoaf artwork is included. See [NOTICE.md](NOTICE.md).
- The animation sheets were generated with Google Gemini from my own reference art. Check the terms of the generator you use for your own work.
- Parts of the code and the docs were written with the help of an AI assistant (Claude). I directed the design, reviewed the results and tested everything on my own machine.
