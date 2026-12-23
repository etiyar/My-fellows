# Chapter 8: the quick way (wizard and one-file packs)

The earlier chapters explain each step. `kod/araclar/karakter_ekle.py` does the repetitive parts for you.

## 1. Start a character

```
python3 kod/araclar/karakter_ekle.py liste
python3 kod/araclar/karakter_ekle.py yeni "Pamuk" --tur dort_ayak --kimlik "cream tabby, torn left ear, green eyes" --asimetrik
```

- `--tur` picks a template from `rehber/turler/`: `dort_ayak` (four legs), `iki_ayak` (a person), `nesne` (a plant, a toy), `ejderha` (four legs and wings). A template lists the clips, frame counts, canvas sizes and a motion sentence for each clip. Edit the JSON if your animal moves differently.
- `--asimetrik` says the character has a one-sided mark (patch, blind eye, bent ear). Mirrored left clips then get a warning.
- The command writes `uretim/onayli/pamuk.pet.json` and a folder `uretim/promptlar/pamuk/` with one ready prompt per clip and a checklist (`YAPILACAKLAR.md`). Nothing is generated yet.

## 2. Generate and drop the sheets

Run each prompt in your image generator (attach the look sheet and your photos). Save every result as `uretim/ham/pamuk_<clip>.jpeg`, for example `pamuk_yurume.jpeg`. The look sheet is `pamuk_kimlik.jpeg`: its colours are used to clean up all other sheets. Judge every result by eye first.

## 2b. Fewer rounds: grid pages

```
python3 kod/araclar/karakter_ekle.py acilar pamuk
python3 kod/araclar/karakter_ekle.py toplu pamuk --paket temel
```

`acilar` writes a turnaround prompt (front, three-quarter, side, back views) and `toplu` writes one prompt per page of clips. Each `.md` file holds only the prompt. Its first line names the images to attach, in order: the approved look sheet, a grid, and (if `uretim/ham/pamuk_acilar.jpeg` exists) the turnaround as a consistency reference. Attach those images, attach the `.md` file, and send one line: `Follow the attached prompt file exactly and generate the image.`

Grids are character independent and shared: `uretim/promptlar/_izgaralar/izgara_<frames per row>.png`, for example `izgara_8-6-6.png`. Save results as `uretim/ham/pamuk_paket_temel.jpeg` (page) and `uretim/ham/pamuk_acilar.jpeg` (turnaround). `isle` cuts every page into rows and treats each row as one clip; `acilar` is a reference only and is never processed as a clip. Use `toplu ... --cikar clip1,clip2` to leave clips out of a page. If the cut frames look far too small, `isle pamuk --aralik 2.8,3.8` narrows the pixel size search.

Packs per type are in `rehber/turler/*.json` under `paketler`. Page size: 3 rows or fewer gave the most consistent frames. Known weak spots: the generator draws the character at a different size on each page, so check clip sizes against the sitting clip; always give wide canvases to winged characters (wings touching the cell edge is the most common warning).

## 3. Process

```
python3 kod/araclar/karakter_ekle.py isle pamuk
```

It cuts frames, snaps colours to the look sheet, places every frame on the same ground line, packages the character and runs the checks. Files it cannot use are listed with the reason. Run it again after each new clip.

## 4. One file for sharing

```
python3 kod/araclar/karakter_ekle.py disa-aktar pamuk
```

This writes `pamuk.karakter` (a zip with only the finished pack). To install a `.karakter` file, put it in the `karakterler` folder next to the app. The "Karakter ekle" (add character) button in the settings panel opens that folder. The pet appears within seconds, without a restart. To replace a pet that is already installed, remove it in the settings panel first. The app refuses files with unexpected contents, never overwrites a character that is already installed, and logs the reason when it refuses.

Only install `.karakter` files from people you trust. The check is strict, but the pictures inside are still someone else's work: respect their licence.

## Privacy

Photos of a person or a pet go to whichever image service you use. Read [Chapter 7](07-gizlilik.md) first. Your own characters stay on your computer: `.gitignore` keeps everything except Hanım and Refik out of the repository.
