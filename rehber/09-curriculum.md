# Chapter 9: The movement curriculum

Every character follows the same order and the same checks. The single source is [`mufredat.json`](mufredat.json). The [pages](02-pages.md) follow it. The check below is extra: you do not need it for your first pet.

## Three rules

1. **Every clip starts in one pose and ends in one pose.** Only bridge clips (sit to stand, stand to lie) move from one pose to another. Bridges also play backwards.
2. **The same pose is the same frame.** A clip starts and ends at the size and place of its pose frame. That is what stops the jump between two clips.
3. **Approved art is not edited by hand.** Shifts, frame order, timing and size go into `duzeltme` ("corrections") in `<pet>.pet.json`. Small pixel repairs are the one exception. Do them with a script and write them down in `docs/kararlar.md`.

Effect clips (`"tip": "efekt"`, fire and smoke) have no body, so no pose or shift is checked for them.

## Lessons

| Lesson | What | Passed when |
|---|---|---|
| 0 | Identity: angles, palette, main poses | A person approves by eye |
| 1 | Sitting, blinking, turning, standing up, walking | Required clips complete, no `KOD` finding |
| 2 | Yawning, stretching, lying down, sleeping | Same |
| 3 | Looking and grooming | Every clip starts and ends in the side sit |
| 4 | Movement and play | Same |
| 5 | Objects | Same |
| 6 | Pair actions | Both pets watched side by side |
| 7 | Special to the kind (flying, fire) | Same |
| 8 | Being carried with the mouse | Each change of clip watched while the pet is lifted, swung and dropped |

Do not order art for the next lesson before this one passes. A character can be released after lesson 1. Lesson 8 needs no bridges, because physics moves the body between its frames. That is why the `held` page comes right after `rest`.

## Check

```
python3 kod/araclar/mufredat.py denetle pamuk        # every finding
python3 kod/araclar/mufredat.py sayfa pamuk          # one master sheet in curriculum order, with json
```

| Kind | Meaning | What to do |
|---|---|---|
| `KOD` | A shift or a scale | Write a correction. For pair clips look first: a shift changes the distance between the two pets |
| `CIZIM` | Wrong pose, missing bridge, art cut off | Ask for a new frame |
| `EKSIK` | Clip missing | Look at the next lesson |
| `BAK` | The tool is not sure | Look, then decide |

Known faults are kept in `mufredat_borc.json`. A new fault breaks the build. So does any change to a clip on that list, better or worse, because somebody has to look again. Only the owner of the project may renew the list (`--borc-yaz`).

## Limits

The tool measures how well frames match. It cannot tell whether a movement looks natural or pretty. Your eyes do that. Write what you see into `bilinen_kusur` ("known faults") in the pet file.
