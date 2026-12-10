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
