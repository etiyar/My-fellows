"""Pages for new movements and for two pets together: one picture and one message each.

    python scene_page.py list
    python scene_page.py page refik_loaf_knead        # uretim/promptlar/scenes/refik_loaf_knead.png and .txt
    python scene_page.py page all --out FOLDER
    python scene_page.py cut refik_box uretim/ham/scenes/refik_box.jpg   # uretim/taslak/scenes/refik_box_sheet.png

Every cell has a flat cyan stand-in of known size (a floor bar or the front of the box), as in prop_page.py:
it gives the scale and the place of the cut. Finished cells come from the approved packs.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

import art_standard
import prop_page as pp
import sheet_cikar

ROOT = pp.ROOT
PAGE = (760, 428)
BAR_H = 8
BOX_RIM, BOX_SEAT = 14, 21  # first row of the box front, height of the floor inside the box (objeler.json)
REFIK = "Refik, a grey brown mackerel tabby cat with a white chest, white paws, yellow eyes and a dark ringed tail"
HANIM = "Hanım, a white cat with two dark patches on the head, a dark ringed tail, pink ears and a small pink nose"
BAL = "Bal, an adult golden retriever, honey coloured, with hanging ears and a feathered tail"
EJDERYA = "Ejderya, a dragon as small as a cat: teal green scales, cream belly plates, orange horns and tail tip, two bat wings"
HANIM_RIGHT = "EYES: strict side view of the head, only ONE eye is visible. It is her right eye: open, olive green with a black pupil, or half closed where the cell says so."
HANIM_LEFT = "EYES: strict side view of the head, only ONE eye is visible. It is her left eye, which is blind: closed in all 8 cells, only a short thin pink line. Never draw an open eye."
HANIM_FRONT = "EYES: her left eye (on the right side of the picture) is blind: closed in all 8 cells, only a short thin pink line. Her right eye (on the left side of the picture) is open and olive green. Never swap them."
AS_FINISHED = "EYES: exactly like in the finished cells."

HEAD = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: {cols} columns and 2 rows, {n} cells.

{who}
The finished cells ({done}) show the approved sprites. They define the exact look, colours, pixel size, head size and level of realism. Keep these poses. Draw the same {pets} in the {empty} empty cells.

"""
BAR = """THE CYAN BAR: every cell has a flat cyan bar, which is the floor. It is a stand-in. Keep it in all {n} cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline. Nothing covers it. Everything that rests on the floor touches its top edge.

"""
TAIL = """ANATOMY: real animals observed from life. Bent elbows, visible wrists, soft curves. Not toys, no human poses, no human smile.
{eyes}
SIZE RULE: every head keeps the same size in all {n} cells. {pets_cap} never grow or shrink.
{style}
Ears, paws, whiskers and tail tips are complete.
"""

LOAF = """SCENE: side view, facing {side}.
ROW 1, from lying down to a "loaf", the way a cat rests with all paws hidden:
 1. Finished: lying, front legs forward.
 2. One front paw is already folded under the chest, the other still lies in front. The body rises a little.
 3. The loaf: both front paws are folded under the chest and hidden, the back is one round curve, the tail is wrapped along the body, the head is up and calm.
 4. The same loaf, not one pixel moved, only the open eye is now half closed.
ROW 2, kneading, a slow loop: the cat pushes its front paws into the soft floor in turn, as into a blanket.
 5. Finished: the front of the body goes down.
 6. The near front paw presses down with spread toes, the far front paw is lifted 6 pixels with curled toes. The head is a little lower, the face is content.
 7. Both front paws are on the floor, the weight is in the middle.
 8. The far front paw presses down with spread toes, the near front paw is lifted 6 pixels with curled toes.
The hind feet, hips and tail base are on exactly the same place in cells 6, 7 and 8. Only the front legs, shoulders and head move.
"""
BOX = """THE CYAN SHAPE: every cell has the front of an open cardboard box as one flat cyan shape. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no cardboard texture. The cat is INSIDE the box, behind the cyan front. Only paws that hold the rim may cover its top edge.

SCENE: front view. The cat plays hide and seek in the box.
ROW 1, sinking into the box:
 1. Finished: sitting in the box, looking at us.
 2. Lower: only the head is visible, the chin rests on the rim.
 3. Lower: only the ears, forehead and eyes look over the rim.
 4. Almost gone: only the tips of both ears are visible.
ROW 2, with the front paws on the rim:
 5. The head and both front paws are visible: the paws hang over the rim left and right of the chin, 6 pixels down on the cyan front.
 6. The same, the head is tilted about 20 degrees to the left side of the picture, curious.
 7. The same as 5, the head is turned a little to the left side of the picture, both sides of the face stay visible.
 8. The same as 5, both ears turned sideways, the head 3 pixels lower, ready to jump.
The paws are on exactly the same place in cells 5, 6, 7 and 8. Nothing of the body is visible below the rim.
"""
JUMP = """SCENE: side view, facing {side}. The cat jumps up and catches a butterfly between its front paws. Every cell has one small cyan square, which stands for the butterfly. Keep it exactly as it is and do not draw a butterfly. Only the paws may cover parts of it.
 1. Finished: the cat stands and looks.
 2. Crouched deep on the hind legs, front paws just above the floor, eyes on the square, tail low.
 3. Take-off: the hind legs are fully stretched, the toes still touch the floor, the front legs reach up, the body is almost upright.
 4. In the air: the hind feet are about 14 pixels above the bar, the body is upright and long, both front paws go around the square from left and right.
 5. The catch, highest point: the hind feet are about 22 pixels above the bar, both front paws hold the square between them, the hind legs are pulled up.
 6. Falling: the front paws are together in front of the chest, the hind legs reach down, the tail is up. The hind feet are about 10 pixels above the bar.
 7. Landing: the hind feet, then the front paws touch the bar, the knees and elbows are bent deep.
 8. Sitting on the floor, holding both front paws together on the ground in front of it and looking under them.
"""
YINYANG = """SCENE: the two cats sleep curled into each other, like the yin and yang sign: one light, one dark, together one round shape. Seen from the side and slightly from above, exactly the view of the finished cell.
 1. Finished: how each cat sleeps alone.
 2. Both cats together, breathing out. The white cat lies on the left, its back is the left outline of the round shape, its head is at the lower right, on the hip of the dark cat. The dark cat lies on the right, its back is the right outline, its head is at the upper left, on the back of the white cat. Each tail follows the outline around the other cat.
 3. The same pose, breathing in: both backs are 2 pixels higher. Nothing else moves.
 4. The same pose as cell 2, one ear of the dark cat is turned back and its front paw lies over the shoulder of the white cat.
Both cats are fully asleep, all eyes are closed. They touch everywhere, there is no gap and no magenta between them. The pair is about 130 pixels of the original pixel size wide, less than the bar.
"""
TAILS = """SCENE: the two cats sit close together and look away from us at something far away. BACK VIEW in cells 2, 3 and 4: we see their backs, the back of the heads and the ears, and no faces.
 1. Finished: both cats from the front, for their colours and size.
 2. Back view: the white cat sits on the left, the dark tabby on the right, the shoulders touch. Both tails lie on the floor behind them, side by side, not touching.
 3. The same bodies. The two tails are raised and cross each other in the middle, the tips begin to curl.
 4. The same bodies. The two tails are wound around each other once, in the shape of a heart, and the dark cat leans its head on the head of the white cat.
From behind the white cat is all white with dark fur at the base of both ears and a dark ringed tail. The tabby is striped along the spine and has a dark ringed tail.
"""
NAP = """SCENE: side view. The dog sleeps curled up and the cat sleeps on top of it.
 1. Finished: how each of them sleeps alone.
 2. The dog lies asleep exactly as in the finished cell. The cat has climbed on its back and is lying down there, front legs folded, eyes half closed.
 3. The cat is curled up asleep on the back of the dog, its body sinks a little into the fur, one front paw hangs down over the side of the dog. Breathing out.
 4. The same pose, breathing in: the back of the dog and the whole cat are 2 pixels higher. Nothing else moves.
The dog lies on exactly the same place in cells 2, 3 and 4. The cat touches only the dog, never the floor. The cat is small next to the dog, exactly as in the finished cell.
"""
HELLO = """SCENE: side view. The cat stands on the left and faces right, the dog is on the right and faces left. They are friends and say hello.
 1. Finished: they look at each other.
 2. The dog lowers its head to the height of the cat, the cat stretches its neck: the two noses touch.
 3. The cat walks under the chin of the dog and rubs its cheek along the chest of the dog, tail straight up. The dog holds still and looks down at it.
 4. The dog licks the top of the head of the cat with a short pink tongue. The cat leans against the front leg of the dog, its eye half closed.
The hind feet of the dog are on exactly the same place in all 4 cells. The cat is small next to the dog, exactly as in the finished cell.
EYES of the cat: strict side view of the head, only its right eye is visible: olive green with a black pupil.
"""


BALL = """THE CYAN BALL: a small flat cyan ball stands for the toy. It is a stand-in: 14 pixels of the original pixel size, one flat colour #00FFFF, no shading, no outline, no yarn. {ball}

"""
EDGE = """THE CYAN WALL: every cell also has one thin upright cyan strip on the right, which is the edge of the screen. It is a stand-in. Keep it exactly as it is in all 8 cells. The cat never crosses it.

SCENE: side view, facing right. The cat stands at the wall, rises on its hind legs and takes a long stretch upwards, like a cat stretching against a door frame.
 1. Finished: standing and looking at the wall.
 2. The weight goes back onto the hind legs, the chest is lifted, the front paws leave the floor, eyes looking up.
 3. Half upright on the hind legs, both front paws touch the wall at the height of its own head.
 4. Higher: the body is nearly upright, both front paws slide up the wall.
 5. The full stretch: the body is one long curve, the hips a little back, both front paws high above the head flat on the wall, toes spread, tail low.
 6. The same as 5, the head tipped back, eyes closed. The mouth is a short closed line, no smile, no open mouth.
 7. The same stretch, the near paw is 8 pixels higher than the far paw, the claws are out.
 8. The same stretch, the far paw is 8 pixels higher than the near paw.
The tail hangs down behind the cat and rests on the floor in cells 3 to 8, in exactly the same shape and place. It never swings to another side.
The hind feet are flat on the floor and on exactly the same place in cells 2 to 8. The front paws touch the left side of the wall without a gap in cells 3 to 8.
"""
WATCH = """SCENE: side view, facing right. The cat sits and follows a feather with its head. Every cell has one small cyan square, which stands for the tip of the feather. Keep it exactly as it is, do not draw a feather.
ROW 1, the head follows the square:
 1. Finished: sitting.
 2. The square is low in front: the head is lowered, the nose points down to it.
 3. The square is level with the head: the head is stretched a little forward, the nose points straight at it.
 4. The square is high above: the chin is lifted, the nose points steeply up.
ROW 2, the same three looks, more excited: the ears point forward, the eye is wide open with a large pupil.
 5. Finished: sitting.
 6. Looking low.
 7. Looking straight ahead.
 8. Looking high up.
The body, legs, paws and tail are exactly the same in all 8 cells, not one pixel moved. Only the neck, head and ears move.
"""
BAL_ROLL = """SCENE: side view, facing {side}. The dog rolls on its back and wants its belly rubbed.
 1. Finished: lying, head up.
 2. It leans over to its side, the upper legs leave the floor, the head sinks to the floor.
 3. On its back: the belly faces up, all four legs are bent loosely in the air, the head lies on the floor upside down, the ears fall open.
 4. The same, the body bends to the left like a banana, the front paws are folded over the chest.
 5. The same as 4, bent to the other side, the tail sweeps over the floor.
 6. It rolls back to its side, the front legs reach for the floor, the head comes up.
In cells 3, 4 and 5 the middle of the back is on exactly the same place.
"""
BAL_PAW = """SCENE: front view, the dog sits and looks at us.
ROW 1, listening:
 1. Finished: sitting straight.
 2. The head is tilted about 12 degrees to the left side of the picture, the ears are raised a little at their base.
 3. The head is tilted about 25 degrees to the left side of the picture, one ear hangs free, the mouth is closed.
 4. The head is tilted about 25 degrees to the right side of the picture.
ROW 2, giving its paw:
 5. Finished: sitting straight.
 6. The front leg on the left side of the picture is lifted, the wrist is bent, the weight goes to the other leg.
 7. The paw is held out to us at the height of the chest, we see its pads. The mouth is slightly open.
 8. The paw goes down again, halfway to the floor.
The hips, hind feet and tail are on exactly the same place in all 8 cells.
"""
BAL_FETCH = """SCENE: side view, facing {side}. The dog brings the ball.
 1. Finished: standing, the ball lies on the floor in front of it.
 2. The head goes down to the floor, the mouth takes the ball at the same place.
 3. Standing like in cell 1, proud, the ball is held in the mouth between the front teeth, the tail is up. Half of the ball is visible.
 4. Play bow: the chest and elbows are on the floor, the hips and tail are up. The ball lies on the floor right in front of the nose. The dog looks up and waits.
The hind feet are on exactly the same place in all 4 cells.
"""
PLAY = """SCENE: side view. The cat is on the left and faces right, the dog is on the right and faces left. They play, friendly and gentle, no teeth.
 1. Finished: they look at each other.
 2. The dog makes a play bow: chest and elbows on the floor, hips and tail up. The cat sits in front of it, one front paw lifted.
 3. The cat taps the nose of the dog with a soft paw. The dog stays in the play bow, eyes half closed.
 4. The dog has rolled to its side, its head on the floor. The cat stands with both front paws on the cheek of the dog.
In cells 2 and 3 the feet of both are on exactly the same place. The cat is small next to the dog, exactly as in the finished cell.
"""
QUARREL = """THE CYAN SHAPE: every cell has the front of an open cardboard box as one flat cyan shape. It is a stand-in. Keep it in all 4 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no cardboard texture. The dark cat is INSIDE the box, behind the cyan front. Only paws may cover its top edge.

SCENE: the dark tabby sits in the box, the white cat stands left of it, faces right and wants to get in. Both feel at home, a funny quarrel, nobody is hurt.
 1. Finished: they look around.
 2. The white cat stands on its hind legs, its front paws on the rim of the box. The two cats look at each other, nose to nose.
 3. The white cat pats the head of the tabby with one paw. The tabby has flat ears and lifts one paw over the rim.
 4. Only the ears and eyes of the tabby look over the rim. The white cat has its chest on the rim and pushes its head into the box.
The white cat stands on the floor, at the height of the bottom edge of the cyan box.
"""
BOX_WALK = """THE CYAN SHAPE: every cell has the front of an open cardboard box as one flat cyan shape. It is a stand-in. Keep it in all 6 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no cardboard texture. The box is as deep as it is high. What is inside the box is hidden behind the cyan front.

SCENE: side view, facing {side}. The cat climbs into the box and comes out again on the other side.
ROW 1, going in. The box is {ahead} the cat:
 1. Finished: the cat stands and looks at the box.
 2. It stands on its hind legs on the floor, next to the box. Both front paws lie on the near end of the rim. The neck is stretched, it looks down into the box, the ears point forward.
 3. It climbs over the end of the box: the head, chest and front legs are already inside and hidden behind the cyan front, only the back, the hips and the tail are visible above the rim and outside. One hind foot still pushes off the floor, the other is pulled up to the rim. The tail is up.
ROW 2, coming out. The box is now behind the cat:
 4. The cat stands inside the box, its legs and belly are hidden behind the cyan front. The head, neck and shoulders look out over the far end of the rim, both front paws lie on that end, it looks down to the floor.
 5. It steps down: both front paws are on the floor outside the box, the body slopes down steeply, the hips are still at the height of the rim, the hind feet are on the rim, the tail is up for balance.
 6. Finished: it stands on the floor and walks away.
The floor is at the height of the bottom edge of the cyan box. The cat is the same size in every cell and faces the same way in all 6 cells.
"""
PANIC = """SCENE: side view, facing {side}. The cat runs away in panic, much faster than its normal run. Funny, not suffering.
 1. Finished: the normal run.
Cells 2 to 6 are one gallop, a loop of five frames, the same cat a moment later each time:
 2. Push-off: both hind feet touch the floor far behind the body, the front legs reach far forward in the air, the body is long and low.
 3. Flight, stretched: all four feet are off the floor, legs far apart, the belly is about 12 pixels above the bar.
 4. The front feet land one after the other under the chest, the hind legs are still in the air behind.
 5. Flight, gathered: all four feet are off the floor and meet under the belly, the back is a high arch.
 6. The hind feet land in front of the front feet, the back is still round, ready to push off again.
In all of cells 2 to 6: ears flat to the back, the eye wide open, the mouth closed, the tail straight back and thick like a bottle brush.
Cells 7 and 8, braking:
 7. All four legs are stretched stiff to the front, the body leans far back, the hips are low, the paws slide over the floor, the tail is up.
 8. It has stopped: sitting low on bent hind legs, the front legs still a little to the front, the head turned back over the shoulder, looking behind itself.
The middle of the body is on exactly the same place in cells 2 to 6; the app moves the cat.
"""
SNEEZE = """SCENE: side view, facing {side}. Something tickles the nose of the dragon and it sneezes. Funny. Do not draw fire, smoke or lines, the app adds them.
 1. Finished: standing.
 2. The nose tickles: the head is a little higher, the eye half closed, the nostrils wide.
 3. It breathes in: the head goes far back and up, the mouth is half open, the eye closed, the chest is big, the wings lift a little.
 4. The sneeze: the head shoots forward and down, the mouth wide open, the eye pressed shut, the neck straight, the wings thrown up.
 5. The moment after: the same place, the mouth still open a little, the eye very wide with surprise, the wings half up.
 6. It sits back on its hind legs, startled at itself, the head pulled back, the eye wide.
 7. It lifts one front paw in front of its mouth, the eye looks to the side, embarrassed.
 8. Calm again: standing like in cell 1, the head a little lower.
The hind feet are on exactly the same place in all 8 cells.
"""
TRIO = """SCENE: side view and slightly from above, exactly the view of the finished cell. All three sleep in one pile.
 1. Finished: how each of them sleeps alone.
 2. The dog lies in the back, asleep as in the finished cell. The white cat is curled up in front of the dog, against its chest. The dark tabby is curled up on the back of the dog. Breathing out.
 3. The same pose, breathing in: every back is 2 pixels higher. Nothing else moves.
 4. The same pose as cell 2, the dog has put its chin on the white cat, and one front paw of the tabby hangs down over the side of the dog.
All eyes are closed. The bodies touch, there is no gap and no magenta between them. The cats are small next to the dog, exactly as in the finished cell.
"""
CHASE = """SCENE: the cat chases its own tail in a tight circle on one spot, a loop of cells 2 to 7.
 1. Finished: standing, facing {side}.
 2. It has seen its tail: the head is turned back over the shoulder, the body bends.
 3. The body is bent into a half circle, the head follows the tail tip, seen from the side.
 4. Seen from the front: the body is bent, the tail tip swings away in front of the nose.
 5. Seen from the other side, facing the opposite way, one front paw reaches for the tail.
 6. Seen from behind: the back of the head and the striped back, the tail swings to the side.
 7. Back in side view, both front paws grab the tail on the floor.
 8. Sitting, a little dizzy, the head tilted, the tail lies in front of the paws.
The middle of the body is on exactly the same place in all cells. The feet touch the bar in every cell.
"""
FRIGHT = """SCENE: side view, facing {side}. Something frightens the cat: it puffs up and hops sideways, the famous stiff cat dance. It looks funny, not suffering.
 1. Finished: standing.
 2. It freezes: the ears turn sideways, the eyes are wide, the legs are stiff.
 3. The back is a high arch, all fur on the back stands up, the tail is up and as thick as a bottle brush.
 4. Hop 1: all four stiff legs leave the floor together, the feet are about 10 pixels above the bar, the arch stays.
 5. It lands on stiff legs, the arch is a little lower.
 6. Hop 2: like cell 4, the feet are about 6 pixels above the bar, the head is turned to us.
 7. It lands. The fur begins to lie down, the tail is half as thick.
 8. Calm again: standing with a low head, it sniffs forward, the tail is thin.
The middle of the body is on exactly the same place in all cells; the app moves the cat.
"""
DRAGON_MEAL = """SCENE: side view, facing {side}. Do not draw a bowl, the app adds it.
ROW 1, eating:
 1. Finished: standing.
 2. The neck bends down, the mouth is 8 pixels above the floor, in front of the front feet.
 3. The mouth is open and takes a bite at the same height.
 4. The head at the same height, the mouth is closed, it chews, the eye is half closed.
ROW 2, drinking:
 5. Finished: standing.
 6. The neck bends down, the mouth is 8 pixels above the floor.
 7. A thin forked tongue touches the water.
 8. The tongue is back in the mouth, the head is 2 pixels higher.
The feet, hips, wings and tail base are on exactly the same place in all 8 cells. The wings stay folded.
"""
DRAGON_CARE = """SCENE: side view, facing {side}.
ROW 1, cleaning its wing:
 1. Finished: sitting.
 2. The near wing opens halfway to the front, the head turns towards it.
 3. The tongue licks the edge of the wing, near the wrist.
 4. The same, the head is 6 pixels further along the edge of the wing, the eye is closed.
ROW 2, rolling on its back like a happy cat:
 5. Finished: lying.
 6. It rolls to its side, the wings are folded tight, the legs leave the floor.
 7. On its back: the cream belly faces up, all four legs are loose in the air, the wings lie flat on the floor left and right, the mouth is a little open.
 8. The same as 7, the body bends to the other side, the tail curls up.
In row 1 the feet and hips are on exactly the same place in all cells.
"""
DRAGON_HOARD = """SCENE: side view, facing {side}. The dragon guards the ball like a treasure.
 1. Finished: standing, it sees the ball.
 2. Both front feet lie on the ball, the head is low over it, the wings are raised a little.
 3. It lies down, the ball is between its front feet, the chin rests on the ball.
 4. It curls its body and tail around the ball, the eye is still open.
 5. Asleep, curled around the ball. Breathing out.
 6. The same, breathing in: the back is 2 pixels higher.
 7. The same as 5, one eye is open and looks around, a small grey puff of smoke at the nostril.
 8. The same as 5, the tail has pulled the ball closer, only the top half of the ball is visible.
"""
DRAGON_WING = """SCENE: side view. The dragon keeps the cat warm.
 1. Finished: how each of them sleeps alone.
 2. The dragon lies with its head up and holds the near wing open like a tent. The cat walks under the wing.
 3. Both sleep: the cat is curled up at the side of the dragon, the wing lies over the back of the cat like a blanket. The head of the cat stays visible. Breathing out.
 4. The same pose, breathing in: both backs and the wing are 2 pixels higher. Nothing else moves.
In cells 3 and 4 the eyes are closed.
"""
DRAGON_SMOKE = """SCENE: side view. The cat is on the left and faces right, the dragon is on the right and faces left. They sit.
 1. Finished: they look at each other.
 2. The dragon blows one small round puff of grey smoke, about 12 pixels, out of its nostrils. The puff floats between the two noses. No fire.
 3. The cat stretches its neck and sniffs at the puff, one front paw is lifted.
 4. The puff is gone. The cat sneezes: the eye is shut, the head is down, the ears are flat. The dragon leans back with raised wings, surprised.
The hips and hind feet of both are on exactly the same place in all 4 cells.
EYES of the cat: strict side view of the head, only its right eye is visible: olive green with a black pupil.
"""


RIDE = """SCENE: side view, facing right. The cat jumps on the back of the dragon and they fly together.
ROW 1, on the floor:
 1. Finished: they sit next to each other.
 2. The dragon stands on all fours with the wings folded back. The cat is in the middle of its jump: the front paws are already on the back of the dragon, the hind legs are stretched behind it in the air.
 3. The cat sits on the back of the dragon, right behind the neck and in front of the wings. The dragon turns its head back and looks at the cat, surprised.
 4. The dragon crouches, ready to take off: knees bent, both wings raised high. The cat lies flat on the back and holds on with its front paws around the neck.
ROW 2, in the air, a loop of one wing beat. The dragon flies level, its legs hang loose:
 5. Both wings are up high. The cat crouches on the back, the front paws around the neck of the dragon, ears forward, eyes wide open, tail streaming back.
 6. Exactly the same dragon and cat, only the wings are halfway down, level with the back.
 7. Exactly the same dragon and cat, only the wings are fully down, below the belly.
 8. Like cell 6, the cat sits upright and looks around happily, the mouth closed. The dragon looks back over its shoulder with a mischievous half closed eye.
In cells 5 to 8 the body of the dragon is on exactly the same place and its feet are about 25 pixels above the bar. The bodies touch without a gap. The near wing is drawn in front of nothing but the body of the dragon: it never hides the head of the cat.
"""
THROW = """SCENE: side view, facing right. In the air the dragon plays a trick on the cat: it rolls over and the cat falls off. Funny, nobody is hurt.
 1. Finished: the dragon flies.
 2. The dragon has rolled to its side, the back faces us. The cat slides over the back, all claws out, eyes very wide.
 3. The dragon is upside down: the belly faces up, the wings are spread. The cat hangs below it, the front paws hold the back spines of the dragon, the body and hind legs hang down.
 4. The dragon is upside down as in cell 3. The cat has let go: it is 12 pixels below the dragon, all four legs spread, the tail thick.
 5. Finished: the cat alone.
 6. The cat alone, falling: its back is down, all four legs are spread up and out, the eyes are very wide, the ears are blown up, the fur is ruffled.
 7. The dragon alone comes out of the roll: the nose points steeply up, the wings are half open.
 8. The dragon alone flies level, the head turned down and back, looking down with a happy open mouth, laughing. The wings are up.
In cells 2, 3 and 4 the dragon is in the upper half of the cell and the cat stays above the bar.
"""
WELCOME = """SCENE: side view. The cat is on the left and faces right, the dog is on the right and faces left. The cat has just fallen from the sky and the dog welcomes it.
 1. Finished: they look at each other.
 2. The cat sits on the floor, a little dizzy, one ear bent, some fur stands up. The dog lowers its head and pushes its nose gently against the cheek of the cat.
 3. The dog licks the whole face of the cat from the chin up with a broad pink tongue. The cat leans back, both eyes squeezed shut, the ears flat, one front paw lifted.
 4. The dog holds its head a little higher again, the mouth open, happy. The cat sits stiff with half closed eyes, the wet fur on its head stands up in three points.
The feet of the dog are on exactly the same place in all 4 cells, the cat sits on exactly the same place in cells 2, 3 and 4. The cat is small next to the dog, exactly as in the finished cell.
"""
CHUTE = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: 4 columns and 2 rows, 8 cells.

THE OBJECT: a small toy parachute for a cat. A round canopy with six panels, red and cream in turn, with a scalloped lower edge and a dark red outline of one pixel. Six thin dark grey lines run from the lower edge of the canopy to one point. No person, no animal, no harness, no text.

THE CYAN BAR: every cell has a flat cyan bar. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline. Nothing covers it.

ROW 1, opening. All lines end in one point, 2 pixels above the middle of the top edge of the bar:
 1. A small packed bundle, 14 pixels wide, floats 40 pixels above the bar. The lines are together, like one string.
 2. The canopy streams up out of the bundle, long and narrow like a closed umbrella, 22 pixels wide and 80 pixels high. The lines are tight.
 3. The canopy is half open, 70 pixels wide, still wrinkled.
 4. Fully open: the canopy is a wide round dome, 120 pixels wide and 55 pixels high, its top is 135 pixels above the bar. Seen exactly from the front, left and right are mirror images.
ROW 2, landing. The bar is now the floor:
 5. The dome sinks: it is 125 pixels wide and flatter, its lower edge is 40 pixels above the bar. The lines are loose and curved.
 6. The canopy touches the floor on the left and right, the middle is still full of air, 35 pixels high, 135 pixels wide.
 7. The canopy lies on the floor, soft folds, 14 pixels high, 140 pixels wide. The lines lie on the floor.
 8. Flat on the floor: one thin wrinkled cloth, 7 pixels high, 140 pixels wide.
The canopy is above the middle of the bar in every cell. The pixel sizes count in the original small pixels: the bar is {bar} pixels wide.
{style}
"""


BAZOOKA = """THE PROP: a big toy cannon tube, olive green with two darker rings, 62 pixels long and 14 pixels thick, open at both ends, no text. The cat holds it with its front paws. Do not draw a rocket, fire or smoke, the app adds them.

SCENE: side view, facing {side}. Slapstick like in an old cartoon: the cat plays a prank with a toy cannon.
 1. Finished: standing.
 2. The cat sits on its hind legs and pulls the tube out from behind its back with both front paws. Half of the tube is still hidden behind the body. A sly half closed eye.
 3. Sitting upright, the tube lies level on its near shoulder and points to the right, both front paws hold it from below. The cheek leans on the tube.
 4. The same pose, not one pixel moved, only the eye is squeezed almost shut, it takes aim.
 5. The recoil: the tube has jumped up and points steeply to the upper right, the cat leans far back on its tail, the eye wide open, the ears blown back, the fur ruffled.
 6. It has fallen on its bottom: the hind legs stick out to the front, the tube lies across its lap, the ears are flat, a surprised eye.
 7. Sitting upright, the tube stands on the floor beside it like a walking stick, one front paw is raised high in triumph, the eye closed with joy, the mouth is a short closed line.
 8. Sitting, the tube is gone, it looks far to the right with a stretched neck, the ears point forward, curious.
The hips are on exactly the same place in cells 2, 3, 4, 7 and 8.
"""
SOOT = """SCENE: side view, facing {side}. Slapstick like in an old cartoon: a toy rocket has gone off next to the dragon. It is only dirty and dizzy, nobody is hurt, no blood, no wounds. Do not draw fire, smoke or stars, the app adds them.
In cells 2 to 7 the dragon is covered with black soot: big dark grey patches on the head, chest and wings, the teal shows through between them, the wing edges are ruffled.
 1. Finished: standing.
 2. Falling through the air, belly up, the four legs and both wings spread loosely, the head hangs back, the tongue hangs out of the mouth. Its back is about 30 pixels above the bar.
 3. It lies flat on its belly on the floor, all four legs spread out, the wings lie flat left and right, the chin is on the floor, the tongue hangs out, the eye is a small spiral.
 4. It has lifted its head a little and coughs: the mouth is open, the eye squeezed shut. The body still lies flat.
 5. Still lying on its belly, the head up, one front paw holds up a thin brown stick with a small white cloth flag. The flag is above its head and hangs to the left. A sorry half closed eye.
 6. The same pose, not one pixel of the body moved, the stick leans to the other side and the flag hangs to the right.
 7. It sits, the head low, the wings hang down, the ears droop, it looks at us out of the corner of its eye.
 8. It shakes itself like a wet dog: standing, the head turned, the wings half open, the soot is almost gone, only a few dark patches are left.
In cells 3, 4, 5 and 6 the belly is on exactly the same place on the floor.
"""
DUEL = """THE PROP: each cat holds one short dark grey stick, 12 pixels long and 4 pixels thick, in its front paws. It is only a handle. Do not draw a blade, a sword, light or sparks, the app adds them. No clothes, no capes, no helmets.

SCENE: side view, two house cats in a play duel. The white cat is on the left and faces right, the dark tabby is on the right and faces left. They stand on their hind legs like real cats that box, with bent knees, a long back and the tail on the floor for balance.
 1. Finished: they look at each other.
 2. Both stand upright on their hind legs, 60 pixels apart, the handle in both front paws in front of the belly, the ears turned a little to the side, serious.
 3. Both have the paws raised, the handles are level with their chins, the bodies lean towards each other.
 4. The white cat strikes from above, the paws high over its head. The tabby bends its knees and holds its handle up in front of its forehead.
 5. The tabby strikes low from the side, the paws at the height of its hip. The white cat has pulled in its belly and lifts one hind foot.
 6. They push: both lean far forward, the paws of both meet in the middle at the height of the chest, the ears are flat, the eyes narrow.
 7. The tabby stands and looks down at the handle in its paws, puzzled, the ears hang to the side. The white cat stands upright and calm, its handle points to the floor.
 8. The white cat sits on all fours and licks its front paw, no handle. The tabby sits on its bottom, the hind legs to the front, the handle lies on the floor in front of it.
The hind feet of both cats are on exactly the same places in cells 2, 3, 4, 6 and 7. The heads keep their size.
EYES of the white cat: strict side view of the head, only its right eye is visible: olive green with a black pupil.
"""
CASE = """THE PROP: a small black suitcase, 40 pixels wide and 26 pixels high, with a silver edge. Inside the lid is a grey panel, on the lower half is one big round red button, 10 pixels wide. No text, no signs, no flags.

SCENE: side view, facing {side}. Slapstick like in an old cartoon: the cat has a mysterious suitcase with a big red button.
 1. Finished: standing.
 2. The cat sits. The closed suitcase stands on the floor in front of it, both front paws are on the lid. A sly half closed eye.
 3. The lid is open, it points straight up at the far side, the red button is visible. The cat bends over it, the eye wide open.
 4. The same suitcase. The cat has turned its head back over its shoulder and checks that nobody is looking.
 5. The same suitcase. One front paw is lifted high above the button, the toes spread, the eye narrow.
 6. The paw is flat on the button and pushes it down, the head is low, the eye squeezed shut.
 7. The same suitcase. The cat looks steeply up to the sky, the neck stretched, the mouth a little open, the ears turned to the side.
 8. The cat has pulled the closed suitcase over its head like a roof and holds it with both front paws, only the nose, the chest and the legs are visible below.
The hips, the tail and the suitcase are on exactly the same place in cells 2 to 7.
"""


FRISBEE = """THE CYAN DISC: a small flat cyan bar, 26 pixels wide and 5 pixels high, stands for a flying disc seen from the side. It is a stand-in: one flat colour #00FFFF, no shading, no outline. In cells 2 and 3 it is finished: keep it exactly where it is. In cell 4 draw the same bar where the text says.

SCENE: side view, facing {side}. The dog leaps up and catches a flying disc with its mouth.
 1. Finished: standing.
 2. Take-off: the hind legs are stretched and the toes still touch the floor, the front legs are pulled up against the chest, the body points up at about 40 degrees, the mouth is wide open right in front of the disc, the eyes look at it, the ears fly back.
 3. In the air, the highest point: all four feet are off the floor, the hind feet about 24 pixels above the bar, the body is long and nearly level, the front legs bent under the chest. The teeth close on the near end of the disc, more than half of the disc sticks out in front of the mouth.
 4. Landing: the front feet touch the floor, the elbows are bent, the hind feet come down behind, the tail is up. The disc is held in the mouth, more than half of it sticks out in front.
The dog has the same size in all 4 cells and never touches the edge of its cell.
"""
WARM_BED = """SCENE: side view, facing {side}. Before it sleeps, the dragon warms the cold floor around itself with its breath, like somebody who warms a bed. Calm and cosy. Do not draw fire, smoke or lines, the app adds them.
 1. Finished: standing.
 2. The neck bends down in a soft curve, the closed mouth is 10 pixels above the floor in front of the front feet, the nostrils are wide, it sniffs at the floor.
 3. The same place, the mouth is half open and points down at the floor in front of it, the chest is big, the eye is half closed: it blows softly at the floor.
 4. The same as 3, the head is 8 pixels closer to the front feet, the mouth a little wider.
 5. The neck is bent back along the body, the head looks backwards over the near shoulder and down, the closed mouth is 12 pixels above the floor beside the hip.
 6. The same as 5, the mouth is half open and blows softly at the floor behind the hip.
 7. It lies down: the front legs are folded, the chest is on the floor, the hips are still a little up, the tail begins to curl around the body, the eye is almost closed.
 8. Finished: asleep.
The hind feet are on exactly the same place in cells 1 to 6. The wings stay folded on the back in all cells.
"""
MELT_SNOW = """SCENE: side view, facing {side}. The dragon looks at the floor in front of it and melts the snow there with its fire. A strong, clear movement with weight: it breathes in, swings its head down and blows. The fire comes out of the mouth, goes DOWN at an angle of about 45 degrees, hits the top of the cyan bar and spreads along it. The fire is pixel art like the dragon: pale yellow core, golden yellow, orange edge, dark orange tips, hard pixel edges, no glow, no smoke, no snow.
 1. Finished: standing.
 2. It breathes in: the neck is drawn back and up in an S curve, the chest is big, the mouth is closed, the eye looks down at the floor in front, the wings are lifted a little. No fire.
 3. The neck swings forward and down, the head is as low as the chest and points down at the floor, the mouth begins to open. No fire.
 4. The neck is stretched forward and down, the head is 25 pixels above the floor, the mouth is wide open and points down at the floor. A short thin jet of fire leaves the mouth and just touches the floor.
 5. The same pose, the front legs are braced. The full jet: narrow at the mouth, wider at the floor. It hits the floor 20 pixels in front of the mouth and splashes into low flames, 45 pixels long on the floor and 14 pixels high.
 6. The same as 5, the head has moved 6 pixels forward, the flames have other shapes and the splash is 10 pixels further ahead.
 7. The same head as 6, the mouth is half closed. The jet is gone, only three small separate flames, 6 pixels high, still burn on the floor.
 8. The head is half way up again, the mouth is closed, it looks at the floor in front of it, satisfied. No fire.
All four feet are on exactly the same place in all 8 cells. The fire never goes up and never leaves its cell.
"""
FESTIVE = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: 4 columns and 2 rows, 8 cells.

THE CAT: every cell already has one finished grey tabby cat. It shows the real size of everything and the pixel size. Keep it in all 8 cells exactly as it is: same place, same size, same pixels, not one pixel moved, never bigger.

THE CYAN BAR: every cell has a flat cyan bar, which is the floor. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline. Nothing covers it.

YOUR WORK: decorations for the turn of the year. No other animal, no person, no face, no text.
ROW 1, one thing stands on the bar in the empty space to the right of the cat. There is a clear gap between the cat and the thing:
 1. A decorated fir tree in a small red pot, one and a half times as high as the sitting cat, not higher: four layers of dark green branches with lighter tips, round red and golden balls, one golden star on the top. No light bulbs, no garland, no snow.
 2. Three wrapped presents close together. The biggest one, red with a golden bow, is only as high as the front legs of the cat. A smaller blue one with a white bow and a tiny green one with a red bow stand in front of it.
 3. One small present, cream with red stripes and a red bow, only as high as the front legs of the cat.
 4. One small flat present, dark blue with golden dots and a golden bow, half as high as the front legs of the cat.
ROW 2, the cat wears a small red Santa hat. The hat is small: it sits between the two ears, both ears stay completely visible left and right of it, and it covers only the forehead, never the eyes. White fur brim, soft red cloth, a small white ball at the end:
 5. The sitting cat with the hat. The point folds over to the right, the ball hangs beside the right ear.
 6. The same, the ball hangs 3 pixels lower.
 7. The sleeping cat with the same hat on its head, tilted with the head. The point lies back over the neck to the left.
 8. The same as cell 7, the ball 2 pixels higher.
{style}
"""


def pet(im, key, clip, index, x, ground, side="right"):
    """`x`: the middle of the frame. A left frame is drawn as it is, not mirrored."""
    f, g = pp.frame(key, clip if clip in ("sit_breath",) else f"{clip}_{side}", index)
    im.paste(f, (x - f.width // 2, ground - g), f)


def bar(im, x, ground, width):
    im.paste(pp.CYAN, (x - width // 2, ground + 1, x + width // 2, ground + 1 + BAR_H))


def box_front():
    """The part of the shipped box that covers the pet, as one flat shape: (mask, height of the whole box)."""
    a = np.asarray(Image.open(ROOT / "kod" / "kedi-core" / "data" / "objeler" / "kutu.png").convert("RGBA"))[..., 3] > 0
    a = a.copy()
    a[:BOX_RIM] = False
    return a


def single(key, side, body, eyes, draw, bar_w=150, who=None, done="row 1 cell 1 and row 2 cell 1", box=False, cols=4, pets="cat"):
    return dict(cols=cols, side=side, body=body, eyes=eyes, draw=draw, bar=0 if box else bar_w, who=who, done=done, pets=pets, key=key)


def loaf(key, side):
    d = {0: [(key, "lie", 2, 0, side)], 4: [(key, "stand", 1, 0, side)]}
    return d


SCENES = {
    "refik_bazooka": dict(single("refik", "right", BAZOOKA, AS_FINISHED, {0: [("refik", "stand", 3, -20, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True, shrink=0.76, fur=0.78,
                          extra=[(52, 62, 40), (76, 92, 56), (102, 122, 72), (134, 152, 98), (34, 38, 34)]),
    "ejderya_soot": dict(single("ejderya", "right", SOOT, AS_FINISHED, {0: [("ejderya", "stand", 3, 0, "right")]}, 160, EJDERYA, "row 1 cell 1", pets="dragon"), shrink=0.9, soot=(2, 3, 4, 5, 6, 7),
                         extra=[(26, 26, 30), (42, 42, 48), (62, 62, 68), (244, 244, 240), (206, 208, 214), (118, 82, 50), (214, 96, 108)]),
    "pair_duel": dict(cols=4, body=DUEL, eyes=AS_FINISHED, bar=170, done="row 1 cell 1", pets="two cats", who=f"{HANIM}. {REFIK}", cool=True, extra=[(58, 60, 68), (92, 96, 106)],
                      close={4: (78, 105, 84, 112), 7: (67, 102, 73, 109)},  # her blind eye
                      draw={0: [("hanim", "stand", 0, -46, "right"), ("refik", "stand", 0, 46, "left")]}),
    "refik_case": dict(single("refik", "right", CASE, AS_FINISHED, {0: [("refik", "stand", 3, -20, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True,
                       extra=[(24, 24, 28), (44, 44, 50), (92, 96, 104), (158, 162, 170), (206, 34, 34), (250, 84, 70), (134, 18, 24)]),
    "refik_watch_feather": dict(single("refik", "right", WATCH, AS_FINISHED, {i: [("refik", "turn", 3, -20, "right")] for i in (0, 4)}, who=REFIK), cool=True, marks={1: (45, 25), 2: (50, 70), 3: (30, 125), 5: (45, 25), 6: (50, 70), 7: (30, 125)}),
    "refik_edge_stretch": dict(single("refik", "right", EDGE, AS_FINISHED, {0: [("refik", "stand", 3, -22, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True, wall=50),
    "refik_loaf_knead": single("refik", "right", LOAF, AS_FINISHED, loaf("refik", "right"), who=REFIK),
    "hanim_loaf_knead": single("hanim", "right", LOAF, HANIM_RIGHT, loaf("hanim", "right"), who=HANIM),
    "hanim_loaf_knead_left": single("hanim", "left", LOAF.replace("only the open eye is now half closed", "only the ears are turned a little to the back"),
                                    HANIM_LEFT, loaf("hanim", "left"), who=HANIM),
    "refik_box": single("refik", "front", BOX, AS_FINISHED, {0: [("refik", "sit_breath", 0, 0, "")]}, who=REFIK, done="row 1 cell 1", box=True),
    "hanim_box": single("hanim", "front", BOX, HANIM_FRONT, {0: [("hanim", "sit_breath", 0, 0, "")]}, who=HANIM, done="row 1 cell 1", box=True),
    "refik_butterfly": dict(single("refik", "right", JUMP, AS_FINISHED, {0: [("refik", "stand", 3, -20, "right")]}, who=REFIK, done="row 1 cell 1"), tag=(24, 138)),
    "pair_yinyang": dict(cols=2, shrink=0.8, body=YINYANG, eyes="EYES: closed in all cells.", bar=240, done="cell 1", pets="two cats", who=f"{HANIM}. {REFIK}",
                         draw={0: [("hanim", "sleep", 0, -58, "right"), ("refik", "sleep", 0, 58, "right")]}),
    "pair_tails": dict(cols=2, body=TAILS, eyes="EYES: not visible in cells 2, 3 and 4.", bar=240, done="cell 1", pets="two cats", who=f"{HANIM}. {REFIK}",
                       draw={0: [("hanim", "sit_breath", 0, -40, ""), ("refik", "sit_breath", 0, 40, "")]}),
    "bal_refik_nap": dict(cols=2, body=NAP, eyes="EYES: closed, except where the cell says half closed.", bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {REFIK}",
                          draw={0: [("bal", "sleep", 0, -50, "right"), ("refik", "sleep", 0, 105, "right")]}),
    "bal_hanim_hello": dict(cols=2, body=HELLO, eyes="The eye of the dog is like in the finished cell.", bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {HANIM}",
                            draw={0: [("hanim", "stand", 3, -122, "right"), ("bal", "stand", 3, 38, "left")]}),
    "bal_roll": single("bal", "right", BAL_ROLL, AS_FINISHED, {0: [("bal", "lie", 2, 10, "right")]}, 200, BAL, "row 1 cell 1", cols=3, pets="dog"),
    "bal_tilt_paw": single("bal", "front", BAL_PAW, AS_FINISHED, {i: [("bal", "sit_breath", 0, 0, "")] for i in (0, 4)}, who=BAL, pets="dog"),
    "bal_fetch": dict(single("bal", "right", BAL_FETCH, AS_FINISHED, {0: [("bal", "stand", 3, -20, "right")]}, 300, BAL, "cell 1", cols=2, pets="dog"),
                      ball=(110, (0,)), ball_text="In cell 1 it is finished. In the other cells draw it where the text says."),
    "bal_frisbee": dict(single("bal", "right", FRISBEE, AS_FINISHED, {0: [("bal", "stand", 3, -20, "right")]}, 300, BAL, "cell 1", cols=2, pets="dog"),
                        discs={1: (92, 150), 2: (104, 158)}),
    "ejderya_warm_bed": single("ejderya", "right", WARM_BED, AS_FINISHED, {0: [("ejderya", "stand", 3, 0, "right")], 7: [("ejderya", "sleep", 0, 0, "right")]}, 160, EJDERYA,
                               "row 1 cell 1 and row 2 cell 4", pets="dragon"),
    "ejderya_melt_snow": dict(single("ejderya", "right", MELT_SNOW, AS_FINISHED, {0: [("ejderya", "stand", 3, -28, "right")]}, 170, EJDERYA, "row 1 cell 1", pets="dragon"), fire=True, shrink=0.92),
    "bal_refik_play": dict(cols=2, body=PLAY, eyes=AS_FINISHED, bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {REFIK}",
                           draw={0: [("refik", "stand", 3, -122, "right"), ("bal", "stand", 3, 38, "left")]}),
    **{f"{k}_box_walk{'_left' if d < 0 else ''}": dict(
        single(k, "left" if d < 0 else "right", BOX_WALK.replace("{ahead}", "in front of"), eyes,
               {0: [(k, "stand", 3, -66 * d, "left" if d < 0 else "right")], 5: [(k, "stand", 3, 66 * d, "left" if d < 0 else "right")]},
               who=who, done="row 1 cell 1 and row 2 cell 3", box=True, cols=3),
        cool=k == "refik", box_dx=[56 * d] * 3 + [-56 * d] * 3)
       for k, d, eyes, who in (("refik", 1, AS_FINISHED, REFIK), ("hanim", 1, HANIM_RIGHT, HANIM), ("hanim", -1, HANIM_LEFT.replace("all 8 cells", "all 6 cells"), HANIM))},
    "refik_panic": dict(single("refik", "right", PANIC, AS_FINISHED, {0: [("refik", "run", 1, 0, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True),
    "hanim_panic": single("hanim", "right", PANIC, HANIM_RIGHT.replace("or half closed where the cell says so", "very wide"), {0: [("hanim", "run", 1, 0, "right")]}, who=HANIM, done="row 1 cell 1") | dict(close={8: (109, 128, 118, 135)}),
    "hanim_panic_left": single("hanim", "left", PANIC.replace("the eye wide open, ", ""), HANIM_LEFT, {0: [("hanim", "run", 1, 0, "left")]}, who=HANIM, done="row 1 cell 1"),
    "ejderya_sneeze": dict(single("ejderya", "right", SNEEZE, AS_FINISHED, {0: [("ejderya", "stand", 3, 0, "right")]}, who=EJDERYA, done="row 1 cell 1", pets="dragon"), shrink=0.75),
    "ejderya_refik_ride": dict(cols=4, shrink=0.85, teal=0.78, side="right", body=RIDE, eyes=AS_FINISHED, bar=160, done="row 1 cell 1", pets="dragon and cat", who=f"{EJDERYA}. {REFIK}", cool=True,
                               draw={0: [("refik", "stand", 0, -46, "right"), ("ejderya", "stand", 0, 36, "right")]}),
    "ejderya_refik_throw": dict(cols=4, shrink={0: 0.85, 6: 1}, side="right", body=THROW, eyes=AS_FINISHED, bar=160, done="row 1 cell 1 and row 2 cell 1", pets="dragon and cat", who=f"{EJDERYA}. {REFIK}", cool=True,
                                draw={0: [("ejderya", "fly", 1, 0, "right")], 4: [("refik", "drop", 0, 0, "right")]}),
    "bal_refik_welcome": dict(cols=2, body=WELCOME, eyes=AS_FINISHED, bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {REFIK}", cool=True,
                              draw={0: [("refik", "stand", 0, -112, "right"), ("bal", "stand", 3, 38, "left")]}),
    "festive": dict(cols=4, text=FESTIVE, bar=170, colours=96,
                    draw={**{i: [("refik", "sit_breath", 0, -52, "")] for i in range(4)}, **{i: [("refik", "sit_breath", 0, 0, "")] for i in (4, 5)},
                          **{i: [("refik", "sleep", 0, 0, "right")] for i in (6, 7)}}),
    "parachute": dict(cols=4, text=CHUTE, bar=150, draw={}, colours=40),
    "pair_box_quarrel": dict(cols=2, cool=True, body=QUARREL, eyes="EYES of the white cat: strict side view of the head, only its right eye is visible: olive green with a black pupil.",
                             bar=0, box_dx=50, done="cell 1", pets="two cats", who=f"{HANIM}. {REFIK}",
                             draw={0: [("refik", "sit_breath", 0, 50, ""), ("hanim", "stand", 3, -78, "right")]}),
    "trio_sleep": dict(cols=2, shrink=0.75, body=TRIO, eyes="EYES: closed in all cells.", bar=340, done="cell 1", pets="three pets", who=f"{BAL}. {HANIM}. {REFIK}",
                       draw={0: [("bal", "sleep", 0, -56, "right"), ("hanim", "sleep", 0, 36, "right"), ("refik", "sleep", 0, 130, "right")]}),
    "refik_tail_chase": dict(single("refik", "right", CHASE, AS_FINISHED, {0: [("refik", "stand", 3, 0, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True),
    "refik_fright": dict(single("refik", "right", FRIGHT, AS_FINISHED, {0: [("refik", "stand", 3, 0, "right")]}, who=REFIK, done="row 1 cell 1"), cool=True),
    "hanim_butterfly": dict(single("hanim", "right", JUMP, HANIM_RIGHT, {0: [("hanim", "stand", 3, -20, "right")]}, who=HANIM, done="row 1 cell 1"), tag=(24, 134),
                            # The far eye is the blind one: closed by the cut (cell: box inside the frame).
                            close={5: (101, 52, 104, 56), 6: (125, 101, 129, 108), 7: (130, 147, 133, 154), 8: (116, 135, 121, 141)}),
    "hanim_butterfly_left": dict(single("hanim", "left", JUMP.replace("eyes on the square", "nose towards the square").replace("and looking under them", "and sniffing at them"),
                                        HANIM_LEFT, {0: [("hanim", "stand", 3, 20, "left")]}, who=HANIM, done="row 1 cell 1"), tag=(-24, 134)),
    "ejderya_meal": single("ejderya", "right", DRAGON_MEAL, AS_FINISHED, {i: [("ejderya", "stand", 3, 0, "right")] for i in (0, 4)}, who=EJDERYA, pets="dragon"),
    "ejderya_care_roll": single("ejderya", "right", DRAGON_CARE, AS_FINISHED, {0: [("ejderya", "stand", 0, 0, "right")], 4: [("ejderya", "lie", 3, 0, "right")]}, who=EJDERYA, pets="dragon"),
    "ejderya_hoard": dict(smoke=True, **single("ejderya", "right", DRAGON_HOARD, AS_FINISHED, {0: [("ejderya", "stand", 3, -20, "right")]}, who=EJDERYA, done="row 1 cell 1", pets="dragon"),
                          ball=(48, range(8)), ball_text="Keep it in cells 1 to 7 exactly where it is. The dragon may cover a part of it."),
    "ejderya_refik_wing": dict(cols=2, body=DRAGON_WING, eyes="EYES: like in the finished cell where they are open.", bar=240, done="cell 1", pets="dragon and cat", who=f"{EJDERYA}. {REFIK}",
                               draw={0: [("ejderya", "sleep", 0, -58, "right"), ("refik", "sleep", 0, 58, "right")]}),
    "ejderya_hanim_smoke": dict(cols=2, smoke=True, body=DRAGON_SMOKE, eyes="The eye of the dragon is like in the finished cell.", bar=240, done="cell 1", pets="dragon and cat", who=f"{EJDERYA}. {HANIM}",
                                draw={0: [("hanim", "stand", 0, -58, "right"), ("ejderya", "stand", 0, 48, "left")]}),
}


def box_at(s, i):
    """How far the box stands from the middle of cell i. A list has one value per cell."""
    d = s.get("box_dx", 0)
    return d[i] if isinstance(d, list) else d


def page(name, out=None):
    s = SCENES[name]
    out = Path(out) if out else ROOT / "uretim" / "promptlar" / "scenes"
    out.mkdir(parents=True, exist_ok=True)
    cols, (w, h) = s["cols"], (PAGE[0] // s["cols"], PAGE[1] // 2)
    im = Image.new("RGB", PAGE, pp.MAGENTA)
    front = box_front()
    for i in range(cols * 2):
        x, ground = (i % cols) * w + w // 2, (i // cols) * h + pp.CELL_GROUND
        for key, clip, index, dx, side in s["draw"].get(i, ()):
            pet(im, key, clip, index, x + dx, ground - (BOX_SEAT if not s["bar"] and not side else 0), side)
        if s["bar"]:
            bar(im, x, ground, s["bar"])
        else:
            m = Image.fromarray((front * 255).astype(np.uint8))
            im.paste(pp.CYAN, (x + box_at(s, i) - m.width // 2, ground + 1 - m.height), m)
        if "ball" in s and i in s["ball"][1]:
            bx = x + s["ball"][0]
            ImageDraw.Draw(im).ellipse((bx - 7, ground - 13, bx + 6, ground), fill=pp.CYAN)
        if i in s.get("discs", ()):
            dx, up = s["discs"][i]
            im.paste(pp.CYAN, (x + dx - 13, ground + 1 - up - 5, x + dx + 13, ground + 1 - up))
        if "wall" in s:
            im.paste(pp.CYAN, (x + s["wall"], ground - 165, x + s["wall"] + 6, ground + 1))
        if i in s.get("marks", ()):
            tx, ty, t = x + s["marks"][i][0], ground + 1 - s["marks"][i][1], pp.TAG // 2
            im.paste(pp.CYAN, (tx - t, ty - t, tx + t, ty + t))
        if "tag" in s:
            tx, ty, t = x + s["tag"][0], ground + 1 - s["tag"][1], pp.TAG // 2
            im.paste(pp.CYAN, (tx - t, ty - t, tx + t, ty + t))
    im.resize((im.width * pp.ZOOM, im.height * pp.ZOOM), Image.NEAREST).save(out / f"{name}.png")
    if "text" in s:
        (out / f"{name}.txt").write_text(s["text"].format(bar=s["bar"], style=art_standard.STYLE), encoding="utf-8")
        return out / f"{name}.png"
    n, one = cols * 2, s["pets"] in ("cat", "dog", "dragon")
    words = dict(cols=cols, n=n, who=(f"THE {s['pets'].upper()}: " if one else "THE PETS: ") + s["who"] + ".", done=s["done"], pets=s["pets"],
                 empty=n - len(s["draw"]), side=s.get("side", "").upper(), eyes=s["eyes"], style=art_standard.STYLE,
                 pets_cap=f"The {s['pets']} and its head" if one else f"The {s['pets']}")
    text = HEAD + (BAR if s["bar"] else "") + (BALL.replace("{ball}", s["ball_text"]) if "ball" in s else "") + s["body"] + TAIL
    (out / f"{name}.txt").write_text(text.format(**words), encoding="utf-8")
    return out / f"{name}.png"


def pack_colours(pets):
    colours = np.concatenate([np.asarray(f).reshape(-1, 4) for p in sorted(pets) for c in ("stand_right", "sleep_right", "sit_breath")
                              for f in art_standard.pack_frames(p, c)])
    colours = np.unique(colours[colours[:, 3] > 0][:, :3], axis=0)
    if len(colours) > 96:
        q = Image.fromarray(colours[None]).quantize(96, method=Image.Quantize.MEDIANCUT)
        colours = np.unique(np.array(q.getpalette()[:288], np.uint8).reshape(-1, 3), axis=0)
    return colours


def cut(name, picture):
    """Every cell at game size: ([RGBA], [text]). One frame is one whole cell, the ground is CELL_GROUND, so the
    place of a pet inside the cell is kept. Scale and place come from the bar or the box."""
    s, im = SCENES[name], Image.open(picture).convert("RGB")
    small = art_standard.picture_problem(picture, PAGE[0])
    if small:
        raise SystemExit(small)
    a = np.asarray(im)
    cols, (H, W) = s["cols"], a.shape[:2]
    size = (PAGE[0] // cols, PAGE[1] // 2)
    if s["bar"]:
        places = [((b[0] + b[1]) / 2, b[2], s["bar"] / (b[1] - b[0])) for b in pp.find_bars(a, cols)]
    else:
        places, front = [], np.where(box_front().any(0))[0]
        wide = front.max() - front.min() + 1
        for i in range(cols * 2):
            top, left = int((i // cols) * H / 2), int((i % cols) * W / cols)
            on = pp.cyan(a[top:int((i // cols + 1) * H / 2), left:int((i % cols + 1) * W / cols)])
            xs, ys = np.where(on.sum(0) > 3)[0], np.where(on.sum(1) > 3)[0]
            dx = box_at(s, i)
            if isinstance(s.get("box_dx"), list):  # the pet may cover the near end of the box: measure from the far end
                k = PAGE[0] / W
                mid = xs.max() + 1 - wide / k / 2 if dx > 0 else xs.min() + wide / k / 2
            else:
                k, mid = wide / (xs.max() - xs.min() + 1), (xs.max() + xs.min() + 1) / 2
            places.append((left + mid - dx / k, top + ys.max() + 1, k))
    k = [p[2] for p in places]
    notes = [f"the cyan shapes differ in size by {max(k) / min(k) - 1:.0%}"] if max(k) / min(k) > 1.02 else []
    pets = {d[0] for draws in s["draw"].values() for d in draws}
    cover, clean = pp.unmix(a)
    if "colours" not in s:
        colours = pack_colours(pets)
    else:  # an object: its own colours
        own = clean[cover > 0.98][::7].astype(np.uint8)
        q = Image.fromarray(own[None]).quantize(s["colours"], method=Image.Quantize.MEDIANCUT)
        colours = np.unique(np.array(q.getpalette()[:s["colours"] * 3], np.uint8).reshape(-1, 3), axis=0)
    if s.get("fire"):  # the colours of the flames in the engine (fx.rs, gecis.rs)
        colours = np.concatenate([colours, np.uint8([(255, 244, 196), (255, 238, 150), (255, 206, 90), (255, 176, 60), (255, 140, 48), (232, 84, 36), (176, 52, 28)])])
    if "extra" in s:  # the colours of a prop
        colours = np.concatenate([colours, np.uint8(s["extra"])])
    if s.get("smoke"):
        colours = np.concatenate([colours, np.uint8([[v, v + 2, v + 6] for v in (130, 155, 175, 195)])])
    if s.get("cool"):
        # The generator drew the grey tabby brown: the fur gets back the grey of the approved cat.
        light = clean.mean(-1)
        brown = (clean[..., 0] - clean[..., 2] > 8) & (clean[..., 0] - clean[..., 2] < 60) & (light < 165) & (clean[..., 1] < clean[..., 0] + 4)
        clean = np.where(brown[..., None], light[..., None] * np.float32((0.97, 0.98, 1.05)), clean)
    if "fur" in s:
        # The generator drew the dark tabby too light. White stays white.
        light = clean.mean(-1)
        k = np.interp(light, (55, 70, 135, 170), (1, s["fur"], s["fur"], 1))
        clean = np.where((np.ptp(clean, axis=-1) < 26)[..., None], clean * k[..., None], clean)
    if "teal" in s:
        # The skin of the wings was drawn lighter than any colour of the pet.
        pale = (clean[..., 1] > 145) & (clean[..., 0] < 125) & (clean[..., 1] - clean[..., 0] > 40)
        clean = np.where(pale[..., None], clean * np.float32(s["teal"]), clean)
    frames = []
    for i, (x, ground, k) in enumerate(places):
        mask = np.zeros((H, W), bool)
        mask[int((i // cols) * H / 2):int((i // cols + 1) * H / 2), int((i % cols) * W / cols):int((i % cols + 1) * W / cols)] = True
        # `shrink`: the generator drew the pets of the empty cells too big, measured by the heads.
        shrink = s.get("shrink", 1)
        k *= 1 if i in s["draw"] else shrink.get(i + 1, shrink[0]) if isinstance(shrink, dict) else shrink
        x0, y0 = x - size[0] / 2 / k, ground - (pp.CELL_GROUND + 1) / k
        g = pp.sample(cover * mask, clean, (x0, y0, x0 + size[0] / k, y0 + size[1] / k), size)
        lab, n = ndimage.label(g[..., 3] > 0, np.ones((3, 3)))
        big = [j + 1 for j, v in enumerate(ndimage.sum(g[..., 3] > 0, lab, range(1, n + 1))) if v >= 6]
        g[~np.isin(lab, big)] = 0
        g = sheet_cikar.palete_yuvarla(g, colours)
        g[g[..., 3] == 0] = 0
        if i + 1 in s.get("close", {}):
            x0, y0, x1, y1 = s["close"][i + 1]
            eye, fur = g[y0:y1, x0:x1], g[y0 - 3, x0 - 1].copy()
            eye[eye[..., 3] > 0] = fur
            line = eye[(y1 - y0) // 2, :3]
            line[line[..., 3] > 0] = (214, 140, 134, 255)
        if i + 1 in s.get("soot", ()):  # the generator drew only a few spots
            ys, xs = np.mgrid[0:g.shape[0], 0:g.shape[1]]
            wave = np.sin(xs * 0.42 + ys * 0.17) + np.sin(ys * 0.51 - xs * 0.13) + np.sin((xs + ys) * 0.29)
            skin = (g[..., 3] > 0) & (g[..., 1].astype(int) > g[..., 0].astype(int) + 14) & (wave > -0.5)
            g[skin, :3] = (g[skin, :3].astype(float).mean(-1, keepdims=True) * 0.55 + 12).astype(np.uint8)
        frames.append(g)
        ys = np.where(g[..., 3].any(1))[0]
        if s["bar"] and len(ys) and abs(pp.CELL_GROUND - int(ys.max())) > 3:
            notes.append(f"cell {i + 1}: lowest pixel {pp.CELL_GROUND - int(ys.max())} px above the ground")
    return frames, notes


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=("list", "page", "cut"))
    ap.add_argument("name", nargs="?")
    ap.add_argument("picture", nargs="?")
    ap.add_argument("--out")
    a = ap.parse_args(argv)
    if a.command == "list":
        print("\n".join(SCENES))
        return 0
    if a.name != "all" and a.name not in SCENES:
        raise SystemExit(f"Unknown page. Use one of: all, {', '.join(SCENES)}")
    if a.command == "cut":
        frames, notes = cut(a.name, a.picture)
        out = Path(a.out) if a.out else ROOT / "uretim" / "taslak" / "scenes"
        out.mkdir(parents=True, exist_ok=True)
        Image.fromarray(np.concatenate(frames, axis=1)).save(out / f"{a.name}_sheet.png")
        print("wrote:", out / f"{a.name}_sheet.png", *notes, sep="\n  ")
        return 0
    for name in SCENES if a.name == "all" else [a.name]:
        print("wrote:", page(name, a.out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
