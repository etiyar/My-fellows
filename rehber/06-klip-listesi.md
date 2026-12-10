# Chapter 6: Clip list

File names are what `paketle.py` looks for (`<pet>_<name>_sheet.png`, or `_sag_sheet` / `_sol_sheet` for right and left). Missing clips are skipped, the engine does something else.

| Engine name | File name part | Frames (as used for Hanım and Refik) | Used for |
|---|---|---|---|
| sit_breath | oturma_nefes | 2 | idle sitting (minimum) |
| sit_blink | oturma_goz_kirpma | 3 | blink, once in a while |
| walk | yurume | 8 | walking (minimum for moving) |
| run | kosma | 6 | running to the ball or after the cursor |
| turn | don | 4 | turning around |
| stand / lie | kalk / yat | 4 / 4 | getting up, lying down |
| stretch / yawn | gerinme / esneme | 8 / 8 | idle extras |
| roll | yuvarlanma | 14 | rolling on the back |
| swat | pati_vurma | 8 | batting at the cursor |
| stalk / pounce | sinsi_yuruyus / atlama | 8 / 8 | hunting the cursor |
| ballhit | top_vurus | 8 | hitting the toy ball (preferred over swat) |
| sleepin / sleep | uyku_kivrik_kopru / uyku_kivrik_nefes | 4 / 2 | falling asleep, sleeping curled up. Also `uyku_flop_*`, `uyku_head_*` for other poses. |

Start with the first three rows. A pet that can only sit and walk is a complete pet.
