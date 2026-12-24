# Appendix (Chapter 8): other ways

You do not need this chapter for the [main way](README.md). Use it if you want one of these:

- to draw or redraw a single clip, or a clip that is on no page,
- to cut a picture by hand with your own settings,
- to use a generator that does better with separate grid pages,
- to add a new kind of character.

## One clip at a time

`new` writes one message per clip in `uretim/promptlar/<key>/`, and a checklist, `TODO.md`. Attach the look sheet and your photos, and send a message. Save the result as `uretim/ham/<key>_<part>.jpeg`, for example `pamuk_yurume.jpeg`. Then run `process`. A single clip replaces the same clip on a page. Judge every picture first, and start with `oturma_nefes` and `yurume`.

Some clips have no motion sentence in the curriculum, such as `scratch` and the pair actions. `new` writes no message for them and `process` does not know them. Write your own message and [cut by hand](#cut-and-pack-by-hand).

You can also write your own message from [`sablon/prompt-klip.md`](sablon/prompt-klip.md). The look can be written from [`sablon/prompt-kimlik.md`](sablon/prompt-kimlik.md). These rules made the difference:

- Say how many frames, in one row, evenly spaced, each the same size. The clips have 1 to 14 frames.
- Say that the body stays in place. Generators like to make the animal walk across the picture, and the app does the moving.
- Describe the motion as for a real animal: "far back leg, far front leg, near back leg, near front leg", "at least 3 paws on the ground in every frame", "frame 8 leads back into frame 1".
- Ask for hard square pixels, a 1 pixel dark outline, no smoothing, no blur.
- Do not ask it to copy another animal's walk frame by frame. That gave a bouncing loop.

The carried pages of Hanım and Refik used the messages in `uretim/promptlar/tasima/` (Turkish notes).

## Cut and pack by hand

```
python3 kod/araclar/sheet_cikar.py uretim/ham/pamuk_yurume.jpeg pamuk yurume 8 --tuval 96x96 --palet uretim/ham/pamuk_look.jpeg
python3 kod/araclar/paketle.py pamuk
python3 kod/araclar/dogrula.py pamuk
```

The cutter takes the picture, the key, the file name part and the number of frames. Its options have Turkish names:

| Option | Meaning |
|---|---|
| `--tuval 96x96` | frame size |
| `--palet` | use only colours of the look sheet |
| `--havada` | for jumps: keep the height above the ground |
| `--yonsuz` | for sitting clips: one file, no mirror |
| `--periyot` | size of one art pixel in the picture, if the guess is wrong |

The packing tool has its own tests: `python3 -m pytest -q kod/araclar` (needs `pytest` and `opencv-python-headless`).

## Grid pages

```
python3 kod/araclar/new_pet.py angles pamuk
python3 kod/araclar/new_pet.py grid pamuk --page start
```

`angles` writes a request for five views, used only as a reference. `grid` writes one request per page of clips. Each `.md` file names the pictures to attach, in order: the look sheet, a layout (an example sheet of Refik or an empty grid), and the five views if `uretim/ham/pamuk_angles.jpeg` exists. Attach them and the `.md` file, and send: `Follow the attached prompt file exactly and generate the image.` Save results as `pamuk_page_start.jpeg` and `pamuk_angles.jpeg` in `uretim/ham/`. Each row of a page becomes one clip. Use `--skip clip1,clip2` to leave clips out. The empty grids are shared by all characters, in `uretim/promptlar/_izgaralar/`.

## Your own kind of character

A kind is a template file in `rehber/turler/`. It lists clips, frame counts, frame sizes, a motion sentence per clip, and pages under `paketler`. These exist: `cat` is `dort_ayak`, `dog` is `kopek`, `dragon` is `ejderha`, `two_legs` is `iki_ayak`, `object` is `nesne`. To add one, copy a file and give its name to `new --kind`.

The animal templates and the tables of this guide come from [`mufredat.json`](mufredat.json). Change it there, then run:

```
python3 kod/araclar/new_pet.py templates
```

A test fails if the files and the curriculum differ.

## Old names

Commands, options and file names in `uretim/ham/` had Turkish names before December 2026. They still work. The tables at the top of `kod/araclar/new_pet.py` list them.
