# Chapter 8: the quick way (wizard and one-file packs)

The earlier chapters explain each step. `kod/araclar/karakter_ekle.py` does the repetitive parts for you.

## 1. Start a character

```
python3 kod/araclar/karakter_ekle.py liste
python3 kod/araclar/karakter_ekle.py yeni "Pamuk" --tur dort_ayak --kimlik "cream tabby, torn left ear, green eyes" --asimetrik
```

- `--tur` picks a template from `rehber/turler/`: `dort_ayak` (four legs), `iki_ayak` (a person), `nesne` (a plant, a toy). A template lists the clips, frame counts, canvas sizes and a motion sentence for each clip. Edit the JSON if your animal moves differently.
- `--asimetrik` says the character has a one-sided mark (patch, blind eye, bent ear). Mirrored left clips then get a warning.
- The command writes `uretim/onayli/pamuk.pet.json` and a folder `uretim/promptlar/pamuk/` with one ready prompt per clip and a checklist (`YAPILACAKLAR.md`). Nothing is generated yet.

## 2. Generate and drop the sheets

Run each prompt in your image generator (attach the look sheet and your photos). Save every result as `uretim/ham/pamuk_<clip>.jpeg`, for example `pamuk_yurume.jpeg`. The look sheet is `pamuk_kimlik.jpeg`: its colours are used to clean up all other sheets. Judge every result by eye first.

## 3. Process

```
python3 kod/araclar/karakter_ekle.py isle pamuk
```

It cuts frames, snaps colours to the look sheet, places every frame on the same ground line, packages the character and runs the checks. Files it cannot use are listed with the reason. Run it again after each new clip.

## 4. One file for sharing

```
python3 kod/araclar/karakter_ekle.py disa-aktar pamuk
```

This writes `pamuk.karakter` (a zip with only the finished pack). To install a `.karakter` file, put it in the `karakterler` folder next to the app (the settings panel has a "Karakter ekle" button that opens it) and restart the app. The app refuses files with unexpected contents, never overwrites a character that is already installed, and logs the reason when it refuses.

Only install `.karakter` files from people you trust. The check is strict, but the pictures inside are still someone else's work: respect their licence.

## Privacy

Photos of a person or a pet go to whichever image service you use. Read [Chapter 7](07-gizlilik.md) first. Your own characters stay on your computer: `.gitignore` keeps everything except Hanım and Refik out of the repository.
