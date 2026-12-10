# Chapter 1: A look sheet for your animal

Everything else copies from this one image, so spend your time here.

## What you need

- 3 to 6 clear photos of your animal: side view, front view, face close-up, and the markings on the back. Daylight, no filters.
- An image generator that accepts a reference image and a text prompt (the examples used Google Gemini).

## Steps

1. Write down the **identity facts** in words before you generate anything: fur colour and pattern, eye colour, tail shape, ear shape, anything special (a missing eye, a notch in an ear, white socks). Put them in `uretim/promptlar/00_<name>_kimlik.md`. The same words go into every later prompt.
2. Use [`sablon/prompt-kimlik.md`](sablon/prompt-kimlik.md) with your photos attached. Ask for **one sprite, side view, facing right, sitting**, on flat magenta (`#FF00FF`).
3. Look at it next to your photo. Fix one thing per round (colour, tail, markings). Stop when you would recognise your animal in 2 seconds at small size.
4. Save the approved image as `uretim/ham/<name>_kimlik.jpeg`. This is the reference you attach to every clip prompt.

## Why magenta

It is a colour that does not occur on animals, so the background can be removed by script without eating the fur. Always ask for "flat pure magenta, no gradient, no shadow".

## A note on honesty to the animal

If your animal has a scar or a missing eye, draw it. People who know them will smile. Say so in the project README so nobody thinks it is a mistake.
