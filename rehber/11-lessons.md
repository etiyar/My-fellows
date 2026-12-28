# Chapter 11: What we learned

Each line here cost us a round of work. Read it before you start, and add your own.

## Where a lesson goes

A lesson that only lives in a note gets forgotten. Put it in the strongest place it fits:

1. **A tool or a test**, if a machine can apply it.
2. **A ready message** in the curriculum or `uretim/promptlar/`, if it is about how to ask for art.
3. **One line in this chapter**, only if a person has to judge it.

Do this at the end of every release or stage. Ask: what took us two rounds? Then delete lines here that a tool now covers.

## Asking an image generator for art

- **Show natural frames, not a mannequin.** We gave the generator a simple grey dummy to show the poses. It copied the dummy: the cat came back with a tube for a body and no joints. Use the character's own approved frames as the picture, and describe the anatomy in words.
- **Keep the viewpoint you already have.** The dragon is only ever seen from the side, so a front view of it looked like somebody in a costume. The side view was right first time.
- **Fewer, larger cells.** Four or six cells on a page gave better anatomy than nine.
- **Say what must not change.** "Head, neck and chest are identical in all four cells. Only the lower back, hind legs and tail move." Without that line, everything drifts.
- **Say what must not be drawn.** No hand, no shadow, no ground, no text.
- **Expect one odd detail per page.** A tail tip in one frame only, a fleck of a wrong colour. Compare the frames with each other before you package them.
- **Give angles in degrees.** "Turns head first, then chest" gave a jump from front view to side view. "Frame 2 is turned 30 degrees, frame 3 is turned 60 degrees" gave an even turn.
- **Say what the body does not do.** The dog stood up on the way to lying down until the message said "the rump stays on the ground and the dog never stands up".
- **Hand back the approved poses.** Boxes that already hold an approved frame fix the scale and make the clips join.
- **Redraw only the bad clips.** A two row page repaired the turn and the lie down. The rest stayed.
- **A smooth painting is fine.** Some pages come back without hard pixels. `process --smooth` turns them into pixels; do not ask again only for that.
- **Size is never right.** The same character comes back larger or smaller on every page. Cut first, then measure and correct ([Chapter 10](10-size.md)).

- **Save the picture with the Download button.** A copied preview is about half the size, and the 1 px outline is gone before you cut. The tools refuse small pictures.

## Movement

- **Look at the change between clips, not only at the clips.** Two good clips can still jump when one follows the other. Most of our faults were there.
- **Look inside the bridge clips.** A clip whose start pose fits no pose may fit an inner frame of a bridge clip. Look there before you accept a debt entry.
- **Keep one point still.** While a pet is carried, its chest stays where it is when the drawing changes and the feet move. We first kept the feet still, and the body dropped 30 to 40 pixels at the moment of release.
- **Physics chooses the frame.** For swinging and falling, do not play a clip on a timer. Let speed and angle pick the frame.
- **Do not pick a target once and forget it.** A cat on its way to its bowl kept walking to the old place after the bowl was moved, and ate from the empty floor. Check the target again whenever the world changes.

## Cutting

- **The scale can change from row to row on one page.** Measure each row from its own first sitting frame, and a turn frame by frame.
- **Do not center a walk on the feet.** The feet move, so the body jumps. Center the walk on the body.
- **A long animal needs a wide canvas.** A dog from the side, with its tail, did not fit a cat box.
- **The background bleeds into the outline.** Pink edges count as background, and pink colours leave the palette.

## Objects

- **An action with an object must be drawn with that object.** We reused the normal sleeping clip for the bed and the box. The cat floats on them instead of sinking in. Eating looks right because it was drawn for a bowl.
- **Give the generator a flat cyan stand-in for the object.** The paws touch something real, and `prop_page.py` removes the stand-in and reads scale and place from it.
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

## Releasing

- **Test what the build machine sees.** Private files on your computer can hide a failing test, or cause one. Move them aside and run the tests again.
- **A lying dog has no feet to stand on.** Lining the frames up by the feet made Bal slide while lying down. The tool now lines up the rear.
- **Watch every new clip move before a release.** The still frames looked right and the slide did not show.
- **Size is not place.** Bal's lifted frames had the right size and jumped 70 px. `kayma.py` now checks every character, `process` runs it and CI fails on a jump.
- **A check that crashes checks nothing.** The curriculum check could not fit a big dog, so CI left him out.
- **A new built-in character appears for everyone who updates.** Say so in the release note.
- **Give every loop a way out.** "Try one by one" never ended; only a test that hung showed it.
- **A copy that moves keeps old test binaries.** Rust tests bake in the folder path. `gonder_oncesi.py` uses one fixed folder and fresh file times.
- **A preview is not a feature.** A version went out with a move that existed only as a GIF. List what is not in the release when you hand it over.

## Keeping things safe

- Keep every raw page the generator gives you. If one is lost, that clip can never be cut again.
- Try restoring your backup once. Our first one did not restore.
- **A pet in a scene with others is on a stage.** Every way to start something from outside (pair clips, greetings, a second scene) must ask `on_stage` first. A test that pulls pets out of every state at random found what reading did not.
- **A place outside the screen depends on the size of the pet.** A fixed distance is enough at size 1 only.
- **Check a plan with the same distance the partner will check.** Host and guest measured from different points, so everybody lay down for a scene that could not start.
- **What others react to is no decoration.** The flame of a sneeze burns the floor even with the effects switched off.
- **Switching off is an event like any other.** A pet that is switched off in the air, in the hand or in a drawing must leave nothing behind, and a repeated "on" must change nothing: the shells send it with every settings change.
- **Every height is a promise that the window can break.** When the flight area shrinks, whatever flies has to sink into it, not jump.
- **Ask where the others are going, not only where they are.** Two pets chose the same warm place because each saw it empty.
- **A small window needs small weather.** The desktop window is a low strip, so rain from the top of the screen would begin in mid air. A little cloud brings its own sky.
- **Show the size, do not write it.** The first page of the festive things gave sizes in pixels, and hats came back as big as a cat. With a finished cat in every cell everything had the right size at once, and the hat sat on its head. The cut takes the cat out again (`scene_pack.py`, `lift_hat`).
- **A pose that melts away belongs to a place.** When the pet is put somewhere else in the same moment, the old pose must not follow it there.
- **Something that moves needs its picture at the moment it meets the pet.** A toy that jumps from the air into the mouth looks like a mistake even when the place is right. Let it slide there over a few steps, and do not fade the pose at the same time.
- **Cause and effect have to touch.** The first dragon breathed into the air and the snow on the floor melted. Every test was green, and the owner saw it at once. When one thing changes another, look at the frame in which they meet.
- **A button to try something must do it every time.** Ours only made a wish that the pet could refuse. We measured: some played on one press in ten. Bring everybody to the place first, then play, and let a test press every button.
- **Do not repeat a test that rolls dice until it is green.** The phone test hoped that a nap would come by itself and failed now and then for weeks. Play the whole list instead of hoping.
- **New decoration needs dice of its own.** A new mood sign took one number from the shared dice, and from then on a parachute opened at another time.
- **Look at all clips on one page.** `gallery.py` puts them side by side. Within an hour it showed a blind eye drawn open and frames that jumped sideways, both released long ago.
- **A shell for a new system gets thin when the core can run a whole screen without a window.** With `desk.rs` the Mac version began with one file of windows, and most of it is tested on Linux.
- **A new default has to be tried with everything that compares it.** Bal got smaller, and five scenes with the cats stopped without a word, because pets in one drawing must be about the same size. The test now plays them with the sizes that everybody comes with.
- **Look at your own pictures as a stranger would.** The portraits in the settings had been cut in half for many versions. We looked at that window again and again for the new layout and saw only the layout; the owner saw it at once. The code took the first bytes of a sheet with two pictures side by side, so every second row came from the other one. Read a frame through `Clip::pixel`, never by counting bytes.
- **Before you make something faster, measure the machine.** The Mac version stuttered on the build machine, and we were sure that the pictures were too big. They were not: a plain sleep of 33 ms took 102 ms there. The app itself needs 14 ms for a step. The trial run now writes both numbers down.
- **Film the whole desktop, with everybody in it.** A film of one scene looks right while a third pet walks through it. `desk_film` plays one press of a button on a full screen and writes a log of who does what, and the log is quicker to read than the film.
- **A small screen makes everything else big.** Distances written in pixels (how far a paw reaches, how fast a leap may be) were right at 100 % only. A small cat swatted at a butterfly it should have jumped at. Multiply by the size of the pet.
- **One more pet is a test of all the others.** With the fifth one, scenes failed that had been safe for months: somebody was on a stage somewhere, and all others waited politely. What the user asks for by hand comes first.
- **Two drawings and a stretch are enough for something that swells.** Our first balloon was computed and looked like plastic. Now the generator draws it full and slack in the same frame, and the rows are stretched between the two.
- **Draw loops as pages of nine cells between two finished poses.** The fill-in tool then keeps the size and the ground, and only the best frames are taken.
- **Test in the development profile.** The release profile with its link step takes minutes for every small change and finds nothing more.
- **Let the computer find the head, and look at the result on one page.** The hat needed a place in about 1800 pictures. Four heads per pet were pointed out by hand, a template search found the rest, and one page with the hat drawn into every picture showed the thirty that were wrong. Nobody had to point at every head.
- **A flag that is set too early is lost.** "Hidden by the basket" was set before the pet took off, and the rule for pets on the floor cleared it again, so the dragon landed in front of the basket and appeared in it later. Set such a thing in the step in which it becomes true.
- **Cut every size from the big page.** The generator draws bigger than the game needs. Five sizes cut one by one stay sharp, one size scaled five times does not, and the balloon fits on every screen.
- **A chase needs one clock.** The dragon flew its own course and the cat ran its own, so the fire burned where nobody was. The place of the hunter now comes from the one that runs.
- **A wing on every second step is a limp.** Give both steps the same body (`even_run.py`), the legs were right all the time.
- **Before you ask for an in-between drawing, look at what the pet can do already.** Nobody had to draw how the cat gets onto the dog: it can leap, turn and lie down.
- **When the tests get slow, the app got slow.** Drops of water looked at every pixel of the cat on every tick, dry or wet, and the engine needed six times as long. Every test was green. The speed is now measured before everything else (`tests/speed.rs`), and a slow engine ends the check after seconds, not after an hour.
