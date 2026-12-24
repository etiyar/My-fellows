# Chapter 8: the quick way (wizard and one-file packs)

The earlier chapters explain each step. `kod/araclar/new_pet.py` does the repetitive parts for you.

Commands and options have Turkish names from before December 2026 (`karakter_ekle` and so on). Old commands and old file names in `uretim/ham/` still work.

## 1. Start a character

```
python3 kod/araclar/new_pet.py list
python3 kod/araclar/new_pet.py new "Pamuk" --kind cat --identity "cream tabby, torn left ear, green eyes" --asymmetric
```

- `--kind` picks a template from `rehber/turler/`: `cat` (any four-legged animal, file `dort_ayak`), `dog` (`kopek`), `dragon` (four legs and wings, `ejderha`), `two_legs` (a person, `iki_ayak`), `object` (a plant, a toy, `nesne`). A template lists the clips, frame counts, canvas sizes and a motion sentence for each clip. The animal templates are generated from `rehber/mufredat.json`: change the sentence there, then run `new_pet.py templates`. A test fails if the two differ.
- `--asymmetric` says the character has a one-sided mark (patch, blind eye, bent ear). Mirrored left clips then get a warning.
- The command writes `uretim/onayli/pamuk.pet.json` and a folder `uretim/promptlar/pamuk/` with one ready prompt per clip and a checklist (`TODO.md`). Nothing is generated yet.

## 2. Generate and drop the sheets

Run each prompt in your image generator (attach the look sheet and your photos). Save every result as `uretim/ham/pamuk_<clip>.jpeg`, for example `pamuk_yurume.jpeg`. The look sheet is `pamuk_look.jpeg`: its colours are used to clean up all other sheets. Judge every result by eye first.

## 2a. The shortest way: one picture and one message per page

```
python3 kod/araclar/new_pet.py page pamuk look
python3 kod/araclar/new_pet.py page pamuk start
```

`look` writes only a message: attach your photos to it. Every other page writes one picture (`page_<page>.png`) and one message (`page_<page>.txt`). Attach the picture, paste the message, save the result under the name that the command prints, run `process`, look at it, then make the next page.

| Page | Clips | After it |
|---|---|---|
| `look` | five views, palette | the look is fixed |
| `start` | breathing, blink, turn, stand up, walk | the character lives on the desktop |
| `rest` | lie down, curl up, sleep, yawn | it sleeps |
| `held` | hanging, lifted, falling | it can be picked up with the mouse |
| `turn` (dogs) | turn and lie down again | use it if the turn or the lie down looks harsh |

The other pages (`care`, `play`, `meal`; `landing`, `flight` and `fire` for a dragon) are optional. The order matters: once a pose is approved, the next picture already shows it in the right box, so clips join in the same frame and the size stays the same.

## 2b. The older way: grid pages

```
python3 kod/araclar/new_pet.py angles pamuk
python3 kod/araclar/new_pet.py grid pamuk --page start
```

`angles` writes a turnaround prompt (front, three-quarter, side, back views) and `grid` writes one prompt per page of clips. Each `.md` file holds only the prompt. Its first line names the images to attach, in order: the approved look sheet, a grid, and (if `uretim/ham/pamuk_angles.jpeg` exists) the turnaround as a consistency reference. Attach those images, attach the `.md` file, and send one line: `Follow the attached prompt file exactly and generate the image.`

Grids are character independent and shared: `uretim/promptlar/_izgaralar/izgara_<frames per row>.png`, for example `izgara_8-6-6.png`. Save results as `uretim/ham/pamuk_page_start.jpeg` (page) and `uretim/ham/pamuk_angles.jpeg` (turnaround). `process` cuts every page into rows and treats each row as one clip; `angles` is a reference only and is never processed as a clip. Use `grid ... --skip clip1,clip2` to leave clips out of a page. If the cut frames look far too small, `process pamuk --period 2.8,3.8` narrows the pixel size search.

Packs per type are in `rehber/turler/*.json` under `paketler`. Page size: 3 rows or fewer gave the most consistent frames. Known weak spots: the generator draws the character at a different size on each page, so check clip sizes against the sitting clip; always give wide canvases to winged characters (wings touching the cell edge is the most common warning).

## 3. Process

```
python3 kod/araclar/new_pet.py process pamuk
```

It cuts frames, snaps colours to the look sheet, places every frame on the same ground line, packages the character and runs the checks. Files it cannot use are listed with the reason. Run it again after each new clip.

## 4. One file for sharing

```
python3 kod/araclar/new_pet.py export pamuk
```

This writes `pamuk.karakter` (a zip with only the finished pack). To install a `.karakter` file, put it in the `karakterler` folder next to the app. The "Karakter ekle" (add character) button in the settings panel opens that folder. On Windows you can also drag the file onto the settings window. The pet appears within seconds, without a restart. If the pet is already installed and the file holds a different version, the settings panel asks "Update?". Your settings stay, and the previous version is kept in the `onceki` folder. The app refuses files with unexpected contents, never overwrites a character without asking, and logs the reason when it refuses.

Only install `.karakter` files from people you trust. The check is strict, but the pictures inside are still someone else's work: respect their licence.

## Privacy

Photos of a person or a pet go to whichever image service you use. Read [Chapter 7](07-gizlilik.md) first. Your own characters stay on your computer: `.gitignore` keeps everything except Hanım, Refik, Bal and Ejderya out of the repository. A working set of dog messages is in `uretim/promptlar/kopek_ornek/`.
