# Chapter 3: Processing and checking

```
python3 kod/araclar/new_pet.py process pamuk
```

## What it does

It reads every picture of your character in `uretim/ham/`. It removes the magenta, finds the pixel grid (generators do not draw on a perfect one), snaps colours to the look sheet, and puts the feet of every frame on one ground line. It writes frames to `uretim/onayli/` and previews to `uretim/taslak/`. Then it packs the character into `kediler/<key>/` and checks it.

Every run cuts every picture in `uretim/ham/` again, with the options you give now. Once a page is good and needs special options, move its picture elsewhere. Its cut frames stay in `uretim/onayli/`.

## Messages

| Message | What to do |
|---|---|
| `processed: none` | No picture worked. Read the `SKIPPED` lines. Check the file names. |
| `Expected 5 rows but found 4` | Ask for the page again, with all rows and clear space between them. |
| `Expected 8 frames. Pieces found: 6` | Frames touch each other, or some are missing, or the background is not flat magenta. Ask again. |
| `this kind has no page called`, `no clip called` or `needs the word page` | The file name is wrong. |
| `does not fit the 96x96 canvas` | The drawing is larger than the frame size. Ask again, try `--period`, or enlarge `canvas` in the [pet file](04-pet-file.md). |
| `very small for the 96x96 canvas` | The pixel size was guessed wrong. Try `--period`. If the art has no hard pixels, use `--smooth`. |
| `WARNING size: sitting is 60 pixels tall but should be 80` | Give each clip the factor that it names, as `"duzeltme": {"sit_breath": {"boy": 1.33}, "walk": {"boy": 1.33}}` ([Chapter 10](10-size.md)). |
| `NOTE ... is in two pictures` | Two pictures hold the same clip. A single clip replaces the one on a page. If that is wrong, move the single picture out of `uretim/ham/`. |
| `NOTE ... the canvas was made wider` or `the body was lined up` | For your information. |
| `this page also needs --ratio` | See `--smooth` below. |
| `not drawn yet` | You have not drawn that clip. Some clips are on no page. |
| `NOTE one sided mark` | See one sided marks below. |
| `moved ... px sideways` | The tool moved a clip into place. Look at it. |
| `JUMP` | The pet would jump between two clips. Check the drawing. |
| `NOT PACKED, the old pack is unchanged` | Cut frames that the pet had are gone. Restore them. To drop those clips on purpose, run `python3 kod/araclar/paketle.py pamuk --klip-silinsin`. |

## Options

**`--period 2.8,3.8`** narrows the search for the pixel size. The number is how many picture pixels make one game pixel. Use it if frames come out far too large or too small.

**`--smooth`** is for a smooth painting without hard pixels. It shrinks the drawing to game size and makes hard pixels. That is fine: do not ask again only for this. The `start`, `rest` and `turn` pages get their scale from the first sitting frame. Other pictures need `--ratio`. A long body that does not fit gets a wider frame.

**`--ratio 0.3`** is game pixels per picture pixel, used with `--smooth`. A first guess: divide the sitting height in the game (two times the height in cm) by the sitting height of the animal in that picture, in pixels. It applies to every picture in that run.

## The checker

`process` also runs the checker. You can run it alone:

```
python3 kod/araclar/dogrula.py pamuk --onizleme
```

It reports half transparent pixels as errors. As warnings it reports: drawing at the frame edge (maybe cut off), loose specks, feet not on one line, sliding feet, a loop whose last frame does not lead into the first, and mirrored left clips of a one sided animal. A warning means "look at this frame". `--onizleme` also shows the first frame at 1x, 2x and 3x size. Wings touching the edge are the most common warning for flying characters, so give them wide frames.

The checker cannot tell whether it looks like your animal. You decide that.

## One sided marks

Left facing clips are mirror copies of the right facing ones. A patch or a blind eye then shows on the wrong side. With `--asymmetric` the tool warns you about it. You can accept it. Or draw the left side yourself, cut it with the [cutter](08-other-ways.md#cut-and-pack-by-hand) under a spare name, copy its `_sag_` file over your `<key>_<clip>_sol_sheet.png`, and run `python3 kod/araclar/paketle.py <key>`. A later `process` mirrors the clip again, so move that clip's picture out of `uretim/ham/` first.
