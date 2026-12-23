# Chapter 10: Size

A character never grows or shrinks between movements. This chapter says how that is kept true.

## The rule

1. **The standard is the head of the sitting character.** Call it 1.00.
2. **The head has the same size in every movement.** It may vary by 5 percent. The measurement itself can be 2 to 3 percent off, so the tool reports anything above 7 percent. A deviation under 10 percent can slip through: always look at before and after.
3. **The outline may change.** A stalking cat is low, open wings are wide. That is pose, not growth.
4. **One art pixel always has the same size.** Size is corrected while packaging, never while the app runs.
5. **Speed follows size.** If the step gets longer, walking, running and stalking get faster by the same factor. Otherwise the feet slide.

## The size card

It lives in `uretim/onayli/<pet>.pet.json` and says where the head is, in which frame:

    "boy": {"olculer": {
      "oturan": ["turn_right", 3, [46, 1, 76, 33]],
      "ayakta": ["walk_right", 0, [54, 24, 89, 54]],
      "pusu":   ["stalk_right", 0, [100, 45, 132, 75]]}}

The first entry (sitting) is the standard. The others exist because the head is drawn from another angle there. Add an entry only after you have approved that frame: the card treats it as correct.

## Steps

1. Write the size card.
2. Run `python3 kod/araclar/boy.py olc <pet>`. It lists the clips that are off and the factor it suggests.
3. Put the factor into `duzeltme`: `"stalk": {"boy": 1.33}`. For a bridge clip give one factor per frame: `"stand": {"boy": [1, 1, 1.1, 1.1]}`.
4. Package with `python3 kod/araclar/paketle.py <pet>`, measure again, compare before and after side by side.
5. If the factor is above 1.5 or the outline breaks, do not scale. Have it drawn again.

## Checks

| What | Where | When |
|---|---|---|
| Is a clip off | `mufredat.py denetle` | Every change (CI) |
| Is the measurement itself right | `test_boy.py`, with frames of known size | Every change (CI) |
| Does size jump between clips as they are played | `mufredat.py gecis` | The pre-release audit button |

The tool gives no number when the head is turned away, tilted or has closed eyes: front sit, looking up, eating, drinking, scratching, sleeping, falling. It marks those clips "look at it". Once a person approves one, it is locked to that exact picture (`boy-gozle` in the list of known faults). One changed pixel and somebody has to look again.

## Başlangıç boyu: gerçek ölçü

Her karakter gerçek oturuş yüksekliğiyle (yerden baş üstüne) başlar. Ölçü kedidir: 40 cm = 80 oyun pikseli.

| Tür | Varsayılan |
|---|---|
| Kedi | 40 cm |
| Köpek | 60 cm (orta boy) |

Cins farklıysa `karakter_ekle.py yeni ... --oturus-cm 75`. Tuval ve kimlik isteği bu sayıdan hesaplanır. Sayfa işlenirken oturuş %8'den fazla saparsa araç `duzeltme` > `boy` katsayısını söyler. Ayarlardaki "boy" kaydırıcısı kişisel tercihtir, bu ölçünün üstüne gelir.

### Sert piksel olmayan çizim

Gemini bazen yumuşak kenarlı çizim verir. Araç piksel ızgarası bulamaz ve "tuvalin çok küçük kısmı" der. `karakter_ekle.py isle <anahtar> --duz-cizim` çizimi gerçek boya indirip sert piksele çevirir. Ölçek sayfanın ilk oturuşundan bulunur (başlangıç ve dinlenme); diğer sayfalarda `--olcek` gerekir. Uzun gövde sığmazsa tuval genişler.
