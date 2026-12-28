# 12. Objects

The app has desktop objects: a bed, a box, two bowls, a scratching post, a sun patch, a butterfly, a paddling pool and a ball. You do not draw them for your pet. They are built into the app. What you may need to draw is the pet using them.

| Object | What the pet needs |
|---|---|
| Bowls, ball | Its own clips, drawn without the object. The app draws the object next to them. |
| Bed, box | Nothing new yet. The pet hops over the rim and uses its normal clips, so it does not sink into the bed. |
| Scratching post | Clips drawn against the post: see below. |
| Pool | `"swim": ["lie"]` in the `roles` of its card, if it can float in its lying pose. A pet that only bends over the edge needs a drawing with the water in it (`pawdip`). |

## The scratching post

A pet that touches an object all over must be drawn together with it. The tool `prop_page.py` does this with a **stand-in**: a flat cyan post in every box of the page. The generator draws the pet against it, so the paws touch something. The tool then removes the cyan like the background. The stand-in has a known height, so it also gives the size and the place of every frame.

**Limit:** today this works only for a cat that already has a standing clip (`stand`) and a rearing clip (`reach`), such as Hanım and Refik. The page is built from those frames. A new character cannot use it yet.

### Steps

1. Make the page and its message. This also writes the message for the post itself.

   ```
   python3 kod/araclar/prop_page.py page refik
   ```

2. Attach `refik_post.png` in your image generator, paste `refik_post.txt`, and save the result with the download button. A copy or a screenshot is too small.
3. Cut it. The command prints how far each paw reaches over the edge of the post and how high the feet are.

   ```
   python3 kod/araclar/prop_page.py cut refik uretim/ham/refik_page_post.png --approve --mirror
   ```

   If the two sides of your pet differ, leave out `--mirror` and draw the left side too. Add `--side left` to both commands.
4. Put the printed contact distance into `"contact"` in the pet file, and pack with `paketle.py`.

A good result: in the two-legged and scratching frames the paws reach 0 to 6 pixels over the edge, and the feet are at most 2 pixels above the ground. A line marked `CHECK` needs a new drawing or a good look.

If some scratching frames make the hind feet slide, leave them out. The frame order is set in the pet file.

### A bowl

Nothing to do: the app looks for the mouth in your `eat` and `drink` frames (the lowest point of the muzzle or the tongue, in the frame with the lowest head) and lets the pet stand so that it is over the middle of the bowl. The front paws must stay behind the head. `cargo run -p kedi-core --example bowl_png -- OUT.png` shows it.

### A feather

The same tool makes a page for a feather toy: add `--what feather` to both commands. The stand-ins are a floor bar and a small square where the paw must land. The Android app uses these clips when a paw goes for the feather.

### The post itself

The post is drawn once, alone. It is 130 game pixels tall.

```
python3 kod/araclar/prop_page.py object uretim/ham/post_object.png direk --height 130
python3 kod/araclar/obje_paketle.py
```

## Quality

New frames must look like the frames that the pet already has. The cut command refuses a picture that is too small and marks soft frames and weak outlines. Do not repair them by hand. Save the picture in full size, or ask for it again.
