# Chapter 2: The pages

Every page is made the same way: [steps 5 to 7](README.md#5-draw-the-first-page).

Make the pages in this order: `look`, `start`, `rest`, `held`, then any others. Once you process a pose, the next picture shows it in the right box. This helps clips join and keeps the size the same.

<!-- generated: pages -->
| Page | Kinds | Clips (file name part) | After it |
|---|---|---|---|
| `look` | cat, dog, dragon | five views of the character | the look is fixed |
| `start` | cat, dog, dragon | oturma_nefes, oturma_goz_kirpma, don, kalk, yurume | the character lives on the desktop |
| `rest` | cat, dog, dragon | yat, uyku_kivrik_kopru, uyku_kivrik_nefes, esneme | it lies down, sleeps and yawns |
| `held` | cat, dog, dragon | tutulma, kaldirma, dusus | it can be picked up with the mouse |
| `turn` | dog | don, yat | use it if the turn or the lie down looks harsh |
| `care` | cat, dog | gerinme, yalanma, kuyruk, kulak | small moves such as stretching |
| `care` | dragon | gerinme | small moves such as stretching |
| `play` | cat | kosma, sinsi_yuruyus, atlama, pati_vurma | running and playing |
| `play` | dog | kosma, top_vurus | running and playing |
| `meal` | cat | mama_yeme, su_yeme, top_vurus | eating, drinking and the like |
| `meal` | dog | mama_yeme, su_yeme | eating, drinking and the like |
| `fall` | dog | kaldirma, dusus, konma | it is lifted, dropped and lands on four feet |
| `landing` | dragon | suzulme, frenleme, degme | it glides and lands after a throw |
| `fire` | dragon | sinsi_yuruyus, kanat_cirpma, ates_ufleme | stalking, flapping and breathing fire |
| `flight` | dragon | havalanma, ucus, inis | it can fly |
<!-- /generated -->

`care`, `play` and `meal` are optional. A dragon also has `landing`, `fire` and `flight`, and needs `flight` to fly. An `object` or `two_legs` character has one page, `basic`, after `look`. Some clips are on no page: see [Chapter 6](06-clip-list.md).

The messages that made Bal, the dog, are in `uretim/promptlar/kopek_ornek/`.

## Judge a page

Look at the raw picture first. Do not run `process` on a picture that you have not checked.

- The number of rows and the number of frames in each row are as the message says.
- It is the same animal in every frame: colours, marks, head size.
- Nothing extra is drawn: no text, ground, shadow or hand.
- Nothing touches the edge of its box.

After `process`, watch the previews. Loops that jump are the most common fault. Judge the movement, not a single frame. Pages with 3 rows or fewer gave the most consistent frames.

Do not repair a bad drawing by hand. Ask again.

## Redo a bad row

Stay in the same chat with the generator. Ask for the whole picture again, changing only the bad row. Say which row and what is wrong. For example: "Row 3 only: frame 2 is turned 30 degrees, frame 3 is turned 60 degrees." Keep the old raw picture somewhere else, save the new one under the same name, and run `process` again. Check every row, because the generator may change more than you asked.

If you run `page` again after `process`, some boxes already hold frames from your pet. The message asks the generator to copy them. Do this only if those frames are good.

Dogs have an extra page, `turn`, which redraws only the turn and the lie down.

## Actions with an object

The app draws the bowl and the ball. The message therefore asks for the pose made for the object, without the object itself. Keep it that way: a clip that was made for something else looks wrong next to an object.

A scratching post is different. The pet touches it all over, so it must be drawn together with it: see [Chapter 12](12-objects.md). The bed and the box use the normal clips for now.

## Being carried

The `held` page has three rows: hanging (4 frames), lifted (1) and falling (1). The app does the swinging. So the body must look limp, with no weight on the legs.
