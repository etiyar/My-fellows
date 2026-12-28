# Chapter 4: The pet file

`new` writes `uretim/onayli/<key>.pet.json`. You can edit it in any text editor. `process` then packs the frames into `kediler/<key>/paketler/temel/`, with a `runtime.json` that the app reads. After an edit you can pack again without cutting:

```
python3 kod/araclar/paketle.py pamuk
```

An example to copy by hand is [`sablon/pet.json`](sablon/pet.json).

| Field | Meaning |
|---|---|
| `name` | shown in the settings panel |
| `profile` | starting temperament: `sakin_nazli` (calm), `dengeli` (balanced), `enerjik_deli` (wild), `tembel` (lazy), `hareketli` (lively). The user can change it later. `new --profile` takes the English words. |
| `icon` | colours of the small head icon. `marks` are `[x, y]` pixels of a second colour on an 11 by 8 grid. |
| `identity` | the facts that go into every message |
| `asymmetric` | `true` if a mark differs left and right |
| `tur` | the template of the kind |
| `oturus_cm` | real sitting height ([Chapter 10](10-size.md)) |
| `size` | how big it is beside the others at the same size: `30` as drawn (also without it), `25` is 25/30 of the drawing. The user sees 100 % for both. |
| `run` | running speed in pixels per second and milliseconds per frame |
| `canvas` | frame size per clip name (`walk`, `sit`, `run`, ...). `new` fills it in. `new_pet.py list` shows the sizes of each kind. |
| `duzeltme` | corrections per clip, applied while packing: `sira` (frame order), `kaydir` (shift in pixels), `sure` (milliseconds per frame), `boy` (size factor) |
| `boy` | the size card ([Chapter 10](10-size.md)) |

Every field is optional. A character without a pet file works, with a grey icon and the balanced temperament.

## Where the hat of the festive mode sits

A finished character may have a `hat` entry in its `kedi.json`. Without it the character wears none.

`"hat": {"size": 1, "clips": {"sit_breath": [[16, 64], [16, 65]]}, "mirror": []}`

`clips` holds one point for every frame of a clip: pixels to the right of the middle of the frame, and pixels over the ground, of the bottom middle of the hat. `size` is 1 for a head as wide as that of a cat drawn 80 pixels tall. `mirror` lists the clips where the point of the hat has to fall to the other side: it falls to the back, so that is every clip that looks to the right. A height below 0 means that the head is out of sight in that frame. A clip without points (upside down, or two pets in one drawing) is played without the hat.

## Where a carried pet hangs

A clip in `runtime.json` may have `grip_px`: `[x, height]`, the point where the hand holds the body, measured from the middle of the frame and from the ground. Without it the app guesses from the height of the drawing. That is fine for a pet seen from the front. A pet seen from the side needs it.

## What the pet is like: the card

A finished character may have a `card` in its `kedi.json`. The engine asks it for meanings and knows no pet by name. Without a card everything works as before.

`"card": {"roles": {"angry": ["honk"], "swim": ["lie"]}, "likes": ["corn"], "avoids": [], "fond": ["hanim"], "kind": "bird"}`

`roles` says which of its clips (without `_right` and `_left`) stand for a meaning: `angry`, `greet`, `swim`, `peck`. `likes` are the gifts it wants out of a parcel: `fish`, `mouse`, `bone`, `stick`, `corn`, `chili`. `avoids` are actions that it never does by itself. `fond` are the pets that it is friendly with. `"kind": "bird"` changes three names in the menu: a bird preens, beats its wings and stretches its neck.

A pet that rests sideways turns round over the front if it has the clips `about_right` and `about_left`: from that side to the viewer, in a few frames. The engine plays one forwards and the other one backwards.
