# Make your own desktop pet: the guide

You do not need to be a programmer for most of this. The engine is generic: it finds every pet folder next to the app and plays whatever clips each pet has. Your job is to produce **pixel art animation strips of your animal**. Hanım and Refik are only the worked example.

## The short version

1. Pick a name for your pet, in lower case without spaces or accents. Below it is `pamuk`.
2. Make a **look sheet** (one approved pixel sprite of your animal) from photos. [Chapter 1](01-kimlik.md)
3. Make the **clips** one by one with an image generator. Start with only `sit_breath` and `walk`. [Chapter 2](02-klipler.md)
4. Cut each generated sheet into clean frames. `kod/araclar/sheet_cikar.py` [Chapter 3](03-kareler.md)
5. Write `uretim/onayli/pamuk.pet.json` (name, temperament, icon colours). Copy [`sablon/pet.json`](sablon/pet.json).
6. Run `python3 kod/araclar/paketle.py`. It builds `kediler/pamuk/`. [Chapter 4](04-paketle.md)
7. Check the clips with `python3 kod/araclar/dogrula.py pamuk`. [Chapter 3](03-kareler.md)
8. Start the app. Your pet appears, with its own entry in the settings panel. [Chapter 5](05-calistir.md)

If you work with an AI assistant, point it at [`SKILL.md`](../SKILL.md) in the repository root: it runs this guide as a conversation with a yes needed at each stage. Privacy notes are in [Chapter 7](07-gizlilik.md).

Add more clips later, one at a time. The engine plays only the clips a pet has, so a pet with just sitting and walking already works. [What each clip is used for](06-klip-listesi.md)

**Shortcut:** `python3 kod/araclar/karakter_ekle.py yeni "Pamuk" --tur dort_ayak` prepares the pet file and a prompt for every clip, and `isle` processes what you bring back. A finished character can be packed into one `.karakter` file. See [Chapter 8](08-karakter-ekle.md).

## Things that save time

- The image generator is the unreliable part. Expect two or three tries per clip. Keep the prompts in `uretim/promptlar/` so you can repeat what worked.
- Judge every sheet **by looking at the animation**, not at a single frame. Loops that jump are the most common fault.
- The generator draws the animal at a different size on every sheet. Do not fight it in the prompt: measure the head and correct it while packaging ([10-boy.md](10-boy.md), Turkish).
- Stay inside one canvas size per clip type. Every frame must stand on the same ground line.
- Left-facing clips are made by mirroring the right-facing ones. If your animal is not symmetrical (a patch, a blind eye, a bent ear), generate the left-facing clip separately.

## About this repository

The prompts and notes for Hanım and Refik are in `uretim/promptlar/` (Turkish, with the English prompts inside). The design decisions are in `docs/`. The guide chapters here are the cleaned up English version of that material.
