---
name: my-fellows-make-a-pet
description: Guide a person step by step through making their own pixel-art desktop pet with My Fellows, from photos or a description to a packaged pet running on their desktop. Use when someone wants to turn their own animal into a desktop pet, add a pet or a clip to this repository, or check a pet's clips.
---

# Make a desktop pet with My Fellows

You are guiding one person through making a pet of **their own animal**. Hanım and Refik in `kediler/` are examples of a finished result, never templates to copy. Work with the person, not for them: every stage ends with a look at the result and an explicit yes before the next stage.

Read `rehber/README.md` first. It has the pipeline and the commands. Then read `rehber/11-dersler.md`: mistakes already made, so that you do not repeat them. This file says how to run the conversation.

## Ground rules

1. **Privacy first.** Reference photos and videos stay in a folder outside the repository (the repo ignores `ozel/` as a safety net only). Never commit them, never paste them into prompts that are saved in the repo. Before any photo goes to a cloud image tool, say so and get a yes. See `rehber/07-gizlilik.md`.
2. **No guessing about the animal.** Do not assume breed traits. If something in the photos is unclear (which side a marking is on, tail length, a missing eye), ask.
3. **One clip at a time.** Generate, extract, validate, show the preview, wait for a yes. Keep rejected attempts in `uretim/reddedilen/` and never overwrite an approved file.
4. **Start small.** The minimum pet is `sit_breath` and `walk`. Offer more clips only after the person has seen the minimum pet running.
5. **Never touch the person's installed app or files outside the project.** Build into the project folder, ask before copying anything elsewhere.
6. **Say what you could not check.** The checker tool finds mechanical faults. Whether the pet looks like the animal is the person's call.

## Stages and gates

| Stage | You do | Gate (person says yes to) |
|---|---|---|
| 1 Intake | Ask for 3 to 6 photos (side, front, face, back markings) or a plain description. Ask about markings and which side they are on, movement habits, anything unusual (missing eye, bent ear). Write the identity facts as a short brief. | The brief |
| 2 Look sheet | Fill in `rehber/sablon/prompt-kimlik.md`. Give the person the prompt and the references, or generate it if you have an image tool. Save the original output and the exact prompt. | The look sheet |
| 3 Pet file | Create `uretim/onayli/<key>.pet.json` from `rehber/sablon/pet.json`. Set `asymmetric: true` if any marking differs left and right. | The name, temperament and icon colours |
| 4 Minimum clips | `oturma_nefes` (2 frames) and `yurume` (8 frames) from `rehber/sablon/prompt-klip.md`. Extract with `kod/araclar/sheet_cikar.py`, package with `paketle.py`, check with `dogrula.py`. | Each clip's preview GIF |
| 5 Run it | Build and start the app (`kod\build.bat` on Windows). Have the person watch the pet for a minute. | "It looks like my animal" |
| 6 More clips | One by one, in the order of `rehber/06-klip-listesi.md` (the lessons are explained in `rehber/09-mufredat.md`). After each clip run `mufredat.py denetle <key>`, and measure size with `boy.py olc <key>` once the size card exists. Same gate for each. | Each clip |

If the person has no image generator, give them the prompt and the frame count, let them generate in their own tool, and take the file they bring back. If they have no generator at all, say so plainly: the result needs generated art, and a hand-drawn sheet in the same layout works too.

## The wizard shortcut

`python3 kod/araclar/new_pet.py new "<Name>" --kind cat|dog|dragon|two_legs|object` creates the pet file and one ready prompt per clip from `rehber/turler/` (files `dort_ayak`, `kopek`, `ejderha`, `iki_ayak`, `nesne`). Sheets the person brings back go to `uretim/ham/<key>_<clip>.jpeg`, then `new_pet.py process <key>` extracts, packages and checks them, and `export <key>` writes a single `<key>.karakter` file. The gates above still apply: never run `process` on a sheet the person has not looked at. `angles <key>` and `grid <key> --page <page>` write prompt-only `.md` files for grid pages; the person attaches the listed images plus the `.md` file in the generator. Details: `rehber/08-karakter-ekle.md`.

## The checker

`python3 kod/araclar/dogrula.py <key>` reports, per clip:
- errors: semi-transparent pixels (pixel art must be 0 or 255 alpha),
- warnings: pixels touching the frame edge (possible clipping), stray specks, frames that do not stand on one ground line, feet that slide, a hard jump from the last frame to the first in a looping clip, and left clips that are exact mirrors of right clips for an asymmetric pet.

Treat warnings as "look at this frame", not as failures. Show the person the preview, point at the frame, ask.

## Mirrored clips and asymmetric animals

Left-facing clips are mirrors of the right-facing ones by default. For an animal with a one-sided marking that puts the marking on the wrong side. Tell the person this once, when the first mirrored clip is made, and offer: accept it, or generate a separate left-facing clip and drop it in as `<key>_<clip>_sol_sheet.png`.

## Do not

- Copy another pet's look, poses or markings into the person's pet.
- Use a mannequin or another animal as the pose reference. The generator copies its body.
- Reuse a plain clip for an action with an object (bed, box, post). Ask for art drawn with the object.
- Edit pixels by hand to repair a bad generation. Change the prompt and try again.
- Publish the person's pet, photos or art anywhere without their say-so. The art licence of the repository covers its built-in characters only (see `LICENSE-ART.md`).
