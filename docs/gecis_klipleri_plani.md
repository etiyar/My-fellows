# Geçiş klipleri planı (9 Aralık 2026)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Amaç: oturma, yürüme ve gerinme arasındaki ani poz kesmelerini kaldırmak (Che'nin 50 sn kayıt incelemesi).

## Tasarım (en az çizimle en çok kazanç)
Davranış zinciri: önden oturma (bekleme) -> **dön** -> yan oturma -> **kalk** -> yürü ya da gerin ya da yuvarlan -> **otur** -> **dön geri** -> önden oturma.
- **Yan oturma poz**: yeni çizim gerekmez. Esneme klibinin 1. karesi zaten yan profil oturma, bekleme karesi olarak oradan alınır.
- **Otur ve dön geri**: yeni çizim gerekmez. Kalk ve dön klipleri tersten oynatılır (oynatıcıya `reverse` eklenecek).
- **Esneme** zaten yan oturmadan başladığı için yalnızca "dön" gerekir. **Yürüme, gerinme ve yuvarlanma** için "dön" ve "kalk" gerekir.

## Çizilecek klipler (her kedi için sağa bakan, sola aynalama ve Hanım'da kör göz kuralı)
| Klip | Kare | Başlangıç | Bitiş |
|---|---|---|---|
| `turn` (dön) | 4 | önden oturma (`sit_breath`) | yan oturma (esneme 1. karesi) |
| `stand` (kalk) | 4 | yan oturma | yürümenin 1. karesi (ayakta yan) |

Toplam: 2 klip x 2 kedi = 4 Gemini üretimi (sola bakanlar aynalamayla). Üretim yöntemi daha önce işleyenle aynı: kimlik sayfası referans, gerçek kedi hareketi adım adım tarif, tek satır sprite sayfası, magenta zemin, her sayfa Che onayıyla.

## Kodda yapılacaklar (çizimler gelince)
1. `Player` ters oynatma (`reverse`) ve `Clip` için ters kullanım.
2. Davranış motoru: yeni durumlar `Turning`, `StandingUp`, `SittingDown`; bekleme "önden" ya da "yan" olarak izlenir. Yan bekleme süresi kısa (1 ile 3 sn), gerekirse yan oturmada ek bekleme kareleri.
3. Eksik klip varsa şimdiki gibi atlanır (geriye uyumlu).

## Sıra
1. Hanım `turn`, 2. Hanım `stand`, 3. Refik `turn`, 4. Refik `stand`. Her biri onaylanmadan sonrakine geçilmez.

## Ek (yürüyüş hızı, kodla yapıldı, 9 Aralık)
Yürüyüş sheet'lerinden ayak kaymasından ölçülen zemin hızı runtime.json'a yazılıyor (`ground_speed_px_s`): Hanım 33,3, Refik 47,3 oyun pikseli/sn (±%20). Önceki ayar Hanım 52, Refik 111 idi, yani ayaklar ciddi kayıyordu. Motor artık ölçülen hızı kullanıyor.


## Durum (9 Aralık 2026, akşam)
Altı köprü klibi Che onayıyla `uretim/onayli` altında: her kedi için `turn` (dön), `stand` (kalk), `lie` (yat), sağ ve sol. Hanım `lie` v2 (orta kareler ölçek düzeltmeli), diğerleri v1. Ham Gemini sayfaları `uretim/ham`, taslaklar `uretim/taslak` (hiçbiri ezilmedi).

Yöntem notu: Gemini orta karelerde pikseli uçlardan yaklaşık %12 büyük çizebiliyor. Çıkarma sırasında kare başına piksel periyodu ölçülür, orta kareler uçların periyoduna göre yeniden ölçeklenir. İlk denemede Gemini gerçekçi boyama verirse (parlama, noktalı zemin) indirilmez, "hard square pixels" uyarısıyla yeniden istenir.

### Motor (yapıldı)
- `Player::reversed(bool)` ve `cycle_remaining_ms()`; köprüler geri dönüşte tersten oynar.
- `paketle.py`: `turn_*`, `stand_*`, `lie_*` (4 kare, 150 ms, tek sefer).
- Davranış: iki oturuş hali (önden bekleme, yandan hazır). Eylem = adım sırası: dön, (kalk | yat), eylem, ters köprüler. Yan oturuşta yarı yarıya 1 ile 3 sn bekler (esneme 1. karesi sabit) ya da ters dönle önden oturuşa döner. Yan oturuştan devam edince yalnızca bakılan yöne eylem seçilir; yön değişecekse önce önden oturuşa dönülür.
- Yürüyüş hedefe varınca adım döngüsünü bitirir (ayakta duruş karesine temiz geçiş), yarım adımda kesilmez.
- Eksik köprü klibi atlanır (eski paketlerle geriye uyumlu). Okşama sırayı keser ve önden oturuşa döner.
- 34 test geçiyor (anim 6, behavior 12, layout 3, pack 5, scene 5, temperament 3). Yeni testler: ters oynatma, hiçbir eylem önden oturuştan doğrudan kesilmez, yürüyüş tam adımda biter.

### Bilinen eksikler
- Gerinme klibinin 1. karesi yürüme 1. karesiyle birebir aynı değil (ayak yerleri farklı): kalk ile gerinme arasında küçük bir kesme kalıyor.
- Roll son kare ile ilk kare birebir değil (IoU 0.75): yat ile roll arasında küçük kesme.
- Yan bekleme sabit kare; nefes hareketi yok.
