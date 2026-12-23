# Chapter 11: What we learned

Each line here cost us a round of work. Read it before you start, and add your own.

## Asking an image generator for art

- **Show natural frames, not a mannequin.** We gave the generator a simple grey dummy to show the poses. It copied the dummy: the cat came back with a tube for a body and no joints. Use the character's own approved frames as the picture, and describe the anatomy in words.
- **Keep the viewpoint you already have.** The dragon is only ever seen from the side, so a front view of it looked like somebody in a costume. The side view was right first time.
- **Fewer, larger cells.** Four or six cells on a page gave better anatomy than nine.
- **Say what must not change.** "Head, neck and chest are identical in all four cells. Only the lower back, hind legs and tail move." Without that line, everything drifts.
- **Say what must not be drawn.** No hand, no shadow, no ground, no text.
- **Expect one odd detail per page.** A tail tip in one frame only, a fleck of a wrong colour. Compare the frames with each other before you package them.
- **Size is never right.** The same character comes back larger or smaller on every page. Cut first, then measure and correct ([Chapter 10](10-boy.md)).

## Movement

- **Look at the change between clips, not only at the clips.** Two good clips can still jump when one follows the other. Most of our faults were there.
- **Keep one point still.** While a pet is carried, its chest stays where it is when the drawing changes and the feet move. We first kept the feet still, and the body dropped 30 to 40 pixels at the moment of release.
- **Physics chooses the frame.** For swinging and falling, do not play a clip on a timer. Let speed and angle pick the frame.
- **Do not pick a target once and forget it.** A cat on its way to its bowl kept walking to the old place after the bowl was moved, and ate from the empty floor. Check the target again whenever the world changes.

## Objects

- **An action with an object must be drawn with that object.** We reused the normal sleeping clip for the bed and the box. The cat floats on them instead of sinking in. Eating looks right because it was drawn for a bowl.
- **Climb over the rim, do not fade in.** The bed and the box now have a rim height and a seat height. The pet hops over the rim by the laws of gravity, and moves behind the front edge only while it is above it. No new drawing was needed.
- **Art pixels of objects and pets must have the same size.** Scaling an object by 0.6 or 1.5 makes its pixels finer or coarser than the pet's, and the eye sees it at once.

## Checking

- **Test the measurement before you trust it.** Change the size of a frame on purpose. If the tool does not report that number, the tool is wrong.
- **Compare something every pose has.** We first compared only equal poses, and missed that the dragon grew by 30 percent when it flew. The head is in every pose.
- **"Could not measure" must not be silent.** Lock such clips to the approved picture, so that a change is noticed.
- **A correction can hide a fault.** After resizing, a cut-off tail moved away from the frame edge and the checker reported it as fixed. Ask of every closed finding: is it really gone?
- **An open problem belongs in a test, not in a note.** The size problem stood in our notes for two weeks.
- **A slow test is a fault too.** Nobody runs it. Write down how long a new check takes.
- **Let somebody else try to prove you wrong.** With all tests green, an independent reviewer still found four real errors.

## Keeping things safe

- Keep every raw page the generator gives you. If one is lost, that clip can never be cut again.
- Try restoring your backup once. Our first one did not restore.
