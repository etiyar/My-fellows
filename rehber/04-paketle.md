# Chapter 4: Packaging

`uretim/onayli/` holds the approved sheets. `python3 kod/araclar/paketle.py` turns them into `kediler/<key>/paketler/temel/` with a `runtime.json` the engine reads.

## The pet file

Create `uretim/onayli/pamuk.pet.json`. Start from [`sablon/pet.json`](sablon/pet.json).

```json
{
  "name": "Pamuk",
  "profile": "dengeli",
  "icon": { "body": [240, 230, 215], "mark": [120, 90, 70], "marks": [[2, 2], [3, 2]] },
  "run": { "speed": 110.0, "frame_ms": 85 },
  "canvas": { "walk": [96, 96] }
}
```

| Field | Meaning |
|---|---|
| `name` | shown in the settings panel |
| `profile` | starting temperament: `sakin_nazli` (calm and gentle), `dengeli` (balanced), `enerjik_deli` (wild and lively), `tembel` (lazy), `hareketli` (active). The user can change it later. |
| `icon` | colours of the little head icon in the panel. `marks` are `[x, y]` pixels of a second colour on an 11x8 grid. |
| `asymmetric` | `true` if a marking differs left and right. Packaging then warns about left clips that are plain mirrors. |
| `run` | running speed in pixels per second and milliseconds per frame |
| `duzeltme` | corrections per clip, applied while packaging: `sira` (frame order), `kaydir` (shift in pixels), `sure` (milliseconds per frame), `boy` (size factor, [Chapter 10](10-boy.md)) |
| `boy` | the size card, [Chapter 10](10-boy.md) |
| `canvas` | optional frame size per clip name (`walk`, `sit`, `run`, ...). Everything left out uses the defaults of Chapter 3. |

Every field is optional. A pet with no pet file still works, with a neutral grey icon and the balanced temperament.

## Where a carried pet hangs

A clip in `runtime.json` may have `grip_px`: `[x, height]`, the point where the hand holds the body, measured from the middle of the frame and from the ground. Without it the engine guesses from the height of the drawing, which is fine for a pet seen from the front. A pet seen from the side needs it.

## Run it

```
python3 kod/araclar/paketle.py
python3 -m pytest -q kod/araclar
```

The first writes the packs. The second checks the packaging tool itself. A new folder `kediler/pamuk/` with `kedi.json` and `paketler/temel/runtime.json` is the result.
