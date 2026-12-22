# Bölüm 9: Hareket müfredatı

Her karakter aynı sırayla üretilir ve aynı denetimden geçer. Kaynak: `mufredat.json`.

## Üç kural
1. **Her klip bir pozda başlar, bir pozda biter.** Pozlar arası geçişi yalnız köprü klipler yapar. Köprüler ters de oynar.
2. **Aynı poz aynı karedir.** Klip, poz karesiyle aynı boyda ve aynı yerde başlar ve biter.
3. **Onaylı çizime elle dokunulmaz.** Kaydırma ve kare sırası `<ad>.pet.json` içindeki `duzeltme` bölümüne yazılır.

## Dersler
| Ders | Konu | Geçme koşulu |
|---|---|---|
| 0 | Kimlik: açılar, palet, ana pozlar | Gözle onay |
| 1 | Oturma, göz kırpma, dönüş, kalkış, yürüme | Zorunlu klipler tam, `KOD` bulgusu 0 |
| 2 | Esneme, gerinme, yatış, uyku | Aynı |
| 3 | Bakış ve bakım | Her klip yan oturmada başlar ve biter |
| 4 | Hareket ve oyun | Aynı |
| 5 | Objeler | Aynı |
| 6 | Eşli hareketler | İki kedi yan yana gözle onay |
| 7 | Türe özel (uçuş, ateş) | Aynı |

Bir ders geçilmeden sonrakine çizim istenmez. Ders 1 bitince karakter yayınlanabilir.

## Denetim
```
python3 kod/araclar/mufredat.py denetle pamuk        # bütün bulgular
python3 kod/araclar/mufredat.py sayfa pamuk          # ana sprite sheet (müfredat sırasında) ve json
```
| Tür | Anlamı | Ne yapılır |
|---|---|---|
| KOD | Kaydırma ya da ölçek | `duzeltme` yaz, çizim isteme |
| CIZIM | Poz yanlış, köprü yok, çizim kesik | Yeni kare iste |
| EKSIK | Klip yok | Sıradaki derse bak |
| BAK | Araç emin değil | Gözle bak, karar ver |

Eski kusurlar `mufredat_borc.json` içinde durur. Yeni kusur CI'yı kırar. Düzelen kusur listeden silinmezse de CI kırılır.

## Sınır
Araç kare eşleşmesi ölçer. Hareketin güzel ve doğal olduğunu ölçmez, onu göz söyler. Gözle bulunan kusur `bilinen_kusur` bölümüne yazılır.
