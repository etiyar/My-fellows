# Uyku planı (9 Aralık 2026)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Amaç: kediler ara sıra, uzun süre ve birkaç farklı tarzda uyusun. Sağa ve sola bakan sürümleri olsun. İleride fareyle rahatsız etme gibi özelliklere zemin hazırlasın.

Referans fotoğraflar (Che gönderdi, başka kedilerin, depoya konmaz): sıkı kıvrık "simit", yarım ay kıvrık (baş patilerin üstünde, kuyruk sarmış), yan yatış ayaklar uzatılmış, yan yatış baş yukarıda yarı uykulu.

## Önerilen tarzlar (kedi başına 3)
1. **Kıvrık (simit)**: karın üstü, gövde yuvarlak, baş ön patilerde, kuyruk dolanmış. En yaygın ve en kolay okunan.
2. **Yan yatış (uzanmış)**: böğür üstü, arka bacaklar uzanmış, baş yerde.
3. **Yan yatış, baş yukarıda (yarı uykulu)**: dinlenme, göz yarı kapalı. Uyku ile uyanıklık arası geçiş olarak da kullanılır.
Gerekirse sonra: ekmek (patiler altta), sırtüstü.

## Üretim (her tarz, her kedi, aynı köprü yöntemi)
1. Statik uyku pozu: kimlik sayfası + referans pozu tarif edilerek Gemini'ye çizdirilir, Che onaylar (uç kare).
2. Köprü: onaylı `lie` son karesi ile uyku pozu uçlarda, 2 orta kare Gemini'de (4 kareli sayfa, aynı yöntem, ölçek düzeltmesiyle).
3. Nefes: uyku pozunun 2 karesi (göğüs hafif kalkar). Önce kodla 1 piksellik yükselme denenir, olmazsa Gemini.
4. Sol sürüm: aynalama. Hanım'da göz kapalı olduğundan kör göz kuralı gerekmez ama pembe yarık kuralı kontrol edilir.

## Motor
- Yeni eylem `sleep_<tarz>`: yan oturuş, `lie` (var), uyku köprüsü, uyku döngüsü (30 ile 120 sn, rastgele), ters köprüler. Ağırlığı düşük, huy parametresine bağlı (uykucu kedi daha sık).
- Uyku sırasında diğer kedi normal davranır. Fareyle rahatsız etme ve okşama uyku döngüsünü keser (ters köprü ile uyanış).
- Ayar menüsünde "Uyku" aç/kapa (ayarlar kalıcılığıyla birlikte, sonraki aşama).

## Sıra
Önce Che'nin yeni derleme videosu (geçişlerin değerlendirmesi). Sonra Hanım kıvrık, Refik kıvrık, diğer tarzlar.

## Durum (2026-12-09)
- Hanım kıvrık uyku tamam: poz, kıvrılma köprüsü, nefes v2 (baş ve gövde birlikte 1 px, 1200 ms). Che: "şimdilik idare eder".
- Motor: Step::Sleep, State::Sleeping, Params.w_sleep ve sleep_ms (30 ile 120 sn). Sıra: lie, sleepin, sleep döngüsü, sleepin ters, lie ters.
- Okşama uyuyan kediyi önce köprülerden uyandırır (pending_pet), sonra okşar.
- Paketleyici: sleepin_*, sleep_* klipleri. Refik klipleri eksik olduğu için uyumaz (geriye uyumlu).
- Sıradaki: Refik kıvrık uyku, sonra diğer stiller. Ayarlar menüsünde uyku açma/kapama sonra.

## Durum (2026-12-09, akşam)
- Kıvrık: Hanım (nefes v2), Refik (nefes v1). Yan yatış "flop": Hanım (112x80 tuval) ve Refik (112x88), nefes v1. Hepsi paketli.
- Motor üç tarz bilir: kıvrık, flop, head (sleep_clips, sleep_styles). Pakette hangisi varsa rastgele seçilir.
- Test modu: tepsi menüsü, Test. Hızlı süreler, tek tıkla eylem, kedi_test.log klip günlüğü.
- Nefes animasyonları (tüm uyku tarzları) Che'nin isteğiyle sonra toplu güncellenecek. Pozlar ve köprüler değişmez, yedek: onayli/*_poz_*.png.
- Sıradaki: "head" tarzı (başı kalkık, yarı uykulu) iki kedi için.

## Durum: "head" tarzı (başı kalkık, yarı uykulu) tamam

- Hanım ve Refik için poz, geçiş (köprü) ve nefes üretildi, sağ ve sol yön paketlendi (`sleepin_head_*`, `sleep_head_*`).
- Hanım tuvali 112x96 (baş kalkık olduğu için yüksek), Refik 112x88. Tüm karelerin en alt dolu satırı `ground_y` üzerinde (Hanım 94, Refik 86).
- Hanım sol yön: kör sol göz `fin.blind()` ile işlendi (ara ve son karelerde).
- Motor üç tarzı rastgele seçer (kıvrık, flop, head). Nefes animasyonları toplu güncellemede yenilenecek.
