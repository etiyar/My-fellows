---
name: my-fellows-make-a-pet
description: Guide a person step by step through making their own pixel-art desktop pet with My Fellows, from photos or a description to a packaged pet running on their desktop. Use when someone wants to turn their own animal into a desktop pet, add a pet or a clip to this repository, or check a pet's clips.
---

# Make a desktop pet with My Fellows

You are guiding one person through making a pet of **their own animal**. Hanım and Refik in `kediler/` are examples of a finished result, never templates to copy. Work with the person, not for them: every stage ends with a look at the result and an explicit yes before the next stage.

Read `rehber/README.md` first. It is the main way, step by step, with the exact commands and what each one prints. Then read `rehber/11-lessons.md`: mistakes already made, so that you do not repeat them. This file says how to run the conversation.

## Ground rules

1. **Privacy first.** Reference photos and videos stay in a folder outside the repository (the repo ignores `ozel/` as a safety net only). Never commit them, never paste them into prompts that are saved in the repo. Before any photo goes to a cloud image tool, say so and get a yes. See `rehber/07-privacy.md`.
2. **No guessing about the animal.** Do not assume breed traits. If something in the photos is unclear (which side a marking is on, tail length, a missing eye), ask.
3. **One page at a time.** Generate, look, process, show the previews, wait for a yes. Keep rejected pictures in `uretim/reddedilen/`.
4. **Start small.** After the `start` page the pet lives on the desktop. Offer more pages only after the person has seen it running.
5. **Never touch the person's installed app or files outside the project.** Build into the project folder, ask before copying anything elsewhere.
6. **Say what you could not check.** The checker tool finds mechanical faults. Whether the pet looks like the animal is the person's call.

## Stages and gates

| Stage | You do | Gate (person says yes to) |
|---|---|---|
| 1 Intake | Ask for 3 to 6 photos (side, front, face, back markings) or a plain description. Ask about markings and which side they are on, movement habits, anything unusual (missing eye, bent ear). Write the identity facts as a short brief. Set up Python and the project (`rehber/README.md`, steps 1 and 2). | The brief |
| 2 Character | `new_pet.py new "<Name>" --kind cat\|dog\|dragon\|two_legs\|object --identity "..."`, with `--asymmetric` for a one sided mark. | The name and the facts |
| 3 Look sheet | `new_pet.py page <key> look`. Give the person the message and the references, or generate it if you have an image tool. Save it as `uretim/ham/<key>_look.jpeg`. | The look sheet |
| 4 First page | `page <key> start`, then `process <key>`. Show the previews in `uretim/taslak/`. For `object` and `two_legs` the page is `basic`. | "It looks like my animal", for each preview |
| 5 Run it | `export <key>`, and have the person install the `.karakter` file (`rehber/05-run.md`) and watch the pet for a minute. | What they saw |
| 6 More pages | `rest`, then `held`, then the optional ones (`rehber/02-pages.md`). Same gate for each. Run `export` again at the end. | Each page |

If the person has no image generator, give them the message and the picture, let them generate in their own tool, and take the file they bring back. If they have no generator at all, say so plainly: the result needs generated art, and a hand-drawn sheet in the same layout works too.

Never run `process` on a picture the person has not looked at. Single clips, grid pages and own kinds (`dort_ayak`, `kopek`, `ejderha`, `iki_ayak`, `nesne` are the built-in template files) are in `rehber/08-other-ways.md`.

## The checker

`python3 kod/araclar/dogrula.py <key>` reports, per clip:
- errors: semi-transparent pixels (pixel art must be 0 or 255 alpha),
- warnings: pixels touching the frame edge (possible clipping), stray specks, frames that do not stand on one ground line, feet that slide, a hard jump from the last frame to the first in a looping clip, and left clips that are exact mirrors of right clips for an asymmetric pet.

Treat warnings as "look at this frame", not as failures. Show the person the preview, point at the frame, ask.

## Mirrored clips and asymmetric animals

Left-facing clips are mirrors of the right-facing ones by default. For an animal with a one-sided marking that puts the marking on the wrong side. Tell the person this once, when the first mirrored clip is made, and offer: accept it, or draw the left side separately (`rehber/03-process.md`).

## Do not

- Copy another pet's look, poses or markings into the person's pet.
- Use a mannequin or another animal as the pose reference. The generator copies its body.
- Reuse a plain clip for an action with an object (bed, box, post). Ask for art drawn with the object.
- Edit pixels by hand to repair a bad generation. Change the message and try again.
- Publish the person's pet, photos or art anywhere without their say-so. The art licence of the repository covers its built-in characters only (see `LICENSE-ART.md`).
