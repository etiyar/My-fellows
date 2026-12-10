# Chapter 3: Clean frames from a generated sheet

Image generators do not draw on a perfect pixel grid, so a script has to find the grid and snap to it.

```
python3 kod/araclar/sheet_cikar.py uretim/ham/Pamuk_yurume.jpeg pamuk yurume 8 --tuval 96x96 --palet uretim/ham/pamuk_kimlik.jpeg
```

| Argument | Meaning |
|---|---|
| image | the generated sheet |
| `pamuk` | pet key (lower case, no spaces) |
| `yurume` | clip name: the file becomes `pamuk_yurume_sag_sheet.png` and a mirrored `_sol_` one |
| `8` | number of frames in the sheet |
| `--tuval 96x96` | frame size. See the table below. |
| `--palet` | snap every colour to a colour that exists in the look sheet (keeps the art from drifting) |
| `--havada` | for jumps: keep the height above the ground between frames |
| `--yonsuz` | for sitting clips: one file, no mirror |
| `--periyot` | the size of one art pixel in the generated image, if the script guesses wrong |

The script removes the magenta, finds the pixel size, samples each frame onto a grid, puts every frame on the same ground line (two pixels above the bottom edge) with the feet centred, and writes the sheets to `uretim/onayli/` plus a preview GIF in `uretim/taslak/`.

## Look at the result

Open the preview GIF. If it warns that the frame is larger than the canvas, raise `--tuval` (for example `112x96`) or check `--periyot`. A wrong pixel size shows as frames that are twice as big as they should be.

## Canvas sizes that worked

| Clip | Size |
|---|---|
| sit, blink, walk, stand | 96x96 |
| swat | 96x128 |
| stalk, pounce, run, ball hit | 112x96 |
| roll, lie, sleep | 112x88 |

If your animal is small or big, use other sizes and put them in the pet file (`canvas`, see Chapter 4).

## Check the clips

```
python3 kod/araclar/paketle.py
python3 kod/araclar/dogrula.py pamuk --onizleme
```

`dogrula.py` flags semi-transparent pixels (an error) and, as warnings to look at: pixels touching the frame edge, stray specks, feet that do not stand on one ground line, a looping clip whose last frame does not lead back into the first, and, if you set `"asymmetric": true` in the pet file, left clips that are plain mirrors of the right ones. `--onizleme` also writes the first frame at 1x, 2x and 3x so you can judge it at the size it will have on the desktop.

If your animal has a one-sided marking (a patch, a missing eye), mirroring puts it on the wrong side. Either accept that, or generate the left-facing clip separately and save it as `<pet>_<clip>_sol_sheet.png`.
