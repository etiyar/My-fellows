# Chapter 2: Generating clips

Each clip is **one row of 2 to 8 frames** on a magenta background, all the same size.

## Order of work

Start small. Do these two first and run the app. Add the rest when you feel like it.

1. `oturma_nefes` (sit_breath, 2 frames): sitting, chest moves a little.
2. `yurume` (walk, 8 frames, facing right): a walk cycle in place.

Then follow the order in [Chapter 6](06-klip-listesi.md). It is arranged so that each new clip starts and ends in a pose you already have.

## The prompt

Copy [`sablon/prompt-klip.md`](sablon/prompt-klip.md), attach the look sheet, and fill in the clip. Rules that made the difference for Hanım and Refik:

- Say **how many frames, in one single row, evenly spaced, each the same size**.
- Say **the body stays in place**: the generator likes to make the animal walk across the sheet. The engine moves the pet, the sheet must not.
- Describe the motion in words you would use for a real animal: "far back leg, far front leg, near back leg, near front leg", "at least 3 paws on the ground in every frame", "frame 8 leads back into frame 1".
- Ask for **hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur**.
- Do not ask it to copy another animal's walk frame by frame. That gave a bouncing loop. Describing a natural walk worked better.

- Attach the character's **own approved frames** as the picture. Do not attach a dummy or another animal: the generator copies the body along with the pose.
- For a page with several poses, say which parts are **identical in every cell** and which parts move.

## Actions with an object

Eating, sleeping in a bed or scratching a post must be drawn **with the object in the picture**. A normal sleeping clip placed on top of a bed looks as if the pet floats.

## Being carried

The engine needs three small sheets: `held` (4 frames), `lift` (1) and `drop` (1). Physics does the swinging, so draw the body limp, with no weight on the legs. Prompts that worked are in `uretim/promptlar/tasima/`.

## Checking

Download the image, put it in `uretim/ham/`, and go to Chapter 3. If the loop jumps or the animal changes colour between frames, do not repair it by hand: change the prompt and try again.
