# Chapter 6: Clip list

The clips are listed in the order to make them. The [pages](02-pages.md) draw the common ones. Others, such as `roll`, are on no page: draw them [one at a time](08-other-ways.md#one-clip-at-a-time). [Chapter 9](09-curriculum.md) explains the lessons. The full data, with start pose, end pose and timing, is in [`mufredat.json`](mufredat.json).

The cut files are named `<key>_<part>_sheet.png`, or `<key>_<part>_sag_sheet.png` and `_sol_sheet.png` for facing right and left. A missing clip is skipped and the pet does something else.

<!-- generated: clips -->
| Lesson | Engine name | File name part | Frames | Used for |
|---|---|---|---|---|
| 1 | sit_breath | oturma_nefes | 2 | idle sitting (**minimum**) |
| 1 | sit_blink | oturma_goz_kirpma | 3 | a blink now and then |
| 1 | turn | don | 4 | turning from the front sit to the side sit |
| 1 | stand | kalk | 4 | getting up. Played backwards: sitting down |
| 1 | walk | yurume | 8 | walking (**minimum** for moving) |
| 2 | yawn | esneme | 8 | yawning |
| 2 | stretch | gerinme | 8 | stretching |
| 2 | lie | yat | 4 | lying down. Played backwards: getting up |
| 2 | sleepin | uyku_kivrik_kopru | 4 | curling up to sleep |
| 2 | sleep | uyku_kivrik_nefes | 2 | sleeping, curled up |
| 2 | sleepin_flop | uyku_flop_kopru | 4 | falling asleep on the side |
| 2 | sleep_flop | uyku_flop_nefes | 2 | sleeping on the side |
| 2 | sleepin_head | uyku_head_kopru | 4 | falling asleep with the head down |
| 2 | sleep_head | uyku_head_nefes | 2 | sleeping with the head down |
| 2 | roll | yuvarlanma | 14 | rolling on the back |
| 3 | gaze | tuy_yakalama | 1 | looking up. Made from the first frame of `reach` |
| 3 | lick | yalanma | 8 | washing |
| 3 | tail | kuyruk | 8 | flicking the tail |
| 3 | ear | kulak | 6 | twitching an ear |
| 4 | run | kosma | 8 | running to the ball or after the cursor |
| 4 | stalk | sinsi_yuruyus | 8 | creeping up on the cursor |
| 4 | pounce | atlama | 8 | the jump at the end of a stalk |
| 4 | ballhit | top_vurus | 8 | hitting the yarn ball |
| 4 | swat | pati_vurma | 8 | batting at the cursor |
| 4 | reach | tuy_yakalama | 8 | reaching for a feather in the air |
| 4 | bat | tuye_vurma | 5 | hitting a feather at head height, sitting |
| 4 | pin | tuyu_tutma | 5 | pinning a feather near the floor |
| 4 | shock | sok | 8 | the charging effect on the phone |
| 5 | eat | mama_yeme | 4 | eating from the bowl |
| 5 | drink | su_yeme | 4 | drinking |
| 5 | scratchin | direge_kalkma | 3 | climbing up to the post. Played backwards: getting down |
| 5 | scratch | tirmalama | 4 | scratching the post |
| 6 | pair_greet | selam | 8 | two pets touch noses |
| 6 | pair_groom | birbirini_yalama | 8 | one washes the other |
| 6 | pair_play | oyun_kavgasi | 8 | play fight |
| 8 | held | tutulma | 4 | hanging from the hand. 1 straight, 2 legs left, 3 legs right, 4 blink |
| 8 | lift | kaldirma | 1 | front lifted, hind feet still on the ground |
| 8 | drop | dusus | 1 | falling |
| 8 | landing | konma | 3 | landing on four feet after a fall |
<!-- /generated -->

## Flying characters

They use lessons 1 and 2 above, and these:

<!-- generated: flying-clips -->
| Lesson | Engine name | File name part | Frames | Used for |
|---|---|---|---|---|
| 7 | flap | kanat_cirpma | 6 | flapping on the ground |
| 7 | breath | ates_ufleme | 6 | breathing fire |
| 7 | takeoff | havalanma | 5 | taking off |
| 7 | fly | ucus | 6 | flying |
| 7 | land | inis | 3 | landing |
| 7 | dive | ates_dalis | 4 | diving down to breathe fire |
| 7 | strafe | ates_tarama | 4 | flying low while breathing fire |
| 7 | stream | ates_akisi | 4 | the stream of fire. Effect, no body |
| 7 | blaze | alev | 6 | flames on what was hit. Effect, no body |
| 7 | smoke | duman | 4 | smoke afterwards. Effect, no body |
| 8 | glide | suzulme | 1 | gliding sideways after a throw |
| 8 | brake | frenleme | 1 | braking close to the ground |
| 8 | touch | degme | 1 | reaching for the ground |
<!-- /generated -->

A pet that can only sit and walk (`sit_breath` and `walk`) is a complete pet.
