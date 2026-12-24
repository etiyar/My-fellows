# İleri özellikler (Che'nin istekleri, sırası sonra)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

- **Refik kenar gerinmesi:** Refik ekranın en kenarına gelir, iki arka ayağı üstünde durup iki ön patisiyle ekranın sağ veya sol üst köşesine doğru gerinir (kapı kenarına tırmanır gibi). Che örnek fotoğraf gönderebilir (depoya konmaz). Yeni klip: kenara yürüme, kalkma, gerinme, iniş. Motor: kenarda (min_x veya max_x yakını) özel eylem.
- Fareden kaçma (aç/kapa).
- Ayarlar menüsünde eylem bazında aç/kapa (uyku dahil) ve kalıcılık.
- Fareyle okşama geliştirmeleri.
- Uyku nefesi toplu güncellemesi (tüm tarzlar).
- Kalan klipler: Refik koşma, pati oyunu, yalanma, ekmek duruşu, kovalama.

## Fare etkileşimi ve ayarlar (taslak plan, 9 Aralık)

Che'nin istekleri: fare yakınken tıklamadan ilgilenme, sinsi yaklaşıp zıplama (pusu), yukarıdaki fareyle oynama, fareyi "tutup" kaçma, ayrı koşma animasyonları, ayarlar menüsü.

Davranış sırası (öneri):
1. Ayarlar menüsü + kalıcılık (`kedi_ayarlar.json`, exe yanında): fareyle oyun kapalı/seyrek/sık, eylem bazında aç/kapa (uyku dahil), kedi bazında. Her yeni davranış bununla kapatılabilir olmalı.
2. Koşma klipleri (`run_right/left`), her iki kedi. Kaçma, kovalama ve pusu sonrası için temel.
3. Fare ilgisi (yalnız kod, yeni klip yok): imleç yakınsa kedi döner, oturup izler. Yalnız fare hareket ederken, bekleyince ilgisini kaybeder.
4. Sinsi yaklaşma: alçak yürüyüş, pusuda bekleme (kıç sallama, döngü), zıplama (pounce). Yeni klipler: `crouch_walk`, `stalk_wait`, `pounce`.
5. Yukarıdaki fareyle oyun: iki arka ayak üstü pati vurma (`swat`), mevcut `stand` kareleri başlangıç olabilir.
6. "Tutup kaçma": kedi imleç üstüne pati koyar, sonra koşarak uzaklaşır. Gerçek imleci taşımak (SetCursorPos) varsayılan kapalı, yalnız ayarlardan açılan deneysel seçenek; varsayılan olarak imleç serbest kalır.

Notlar: imleç konumu Win32'de `GetCursorPos` ile okunur. Davranışlar öncelik sırasında uyku ve okşamanın altındadır. Test modunda tetiklenebilir olmalı (tepsi menüsü "Test").

## Kediler arası etkileşim (9 Aralık 2026, Che'nin notu)
- Bir kedi uyurken diğeri onun önünden geçebilsin. Şu an yürüyen kedi uyuyan kediye `MIN_GAP` (64 piksel) kadar yaklaşınca duruyor, yani geçemiyor. Fikir: uyuyan kedi engel sayılmasın, yürüyen kedi onun önünden (önde çizilerek) geçsin. Çizim sırası (z) kuralı gerekir: geçen kedi her zaman uyuyanın önünde.
- Yan fikirler (ayrı karar): geçerken uyuyan kedinin kulağı oynayabilir ya da uyanabilir (ayarlı, seyrek). Koşan kedi için de aynı kural düşünülmeli. Koşarken oturan kediye binme sorunu (videoda görüldü) aynı kodla çözülebilir.

## Oyun topu (Che'nin fikri, 9 Aralık 2026)
- Ekranda yerde duran bir top. İmleçle tutulup (basılı tutarak sürüklenip) yukarıdan bırakılabilir. Top yerçekimiyle düşer, bırakıldığı yüksekliğe göre sekerek biraz zıplar, sonra yuvarlanıp durur.
- Yakındaki kedi topa koşup oynar (pati vurur, top yuvarlanır, kedi arkasından koşar).
- Ayarlar: topun açık/kapalı olması ve kedilerin top oyunu sıklığı (Kapalı, Seyrek, Normal, Sık). Fare oyunlarındaki gibi bekleme süresi ve karaktere bağlı eğilim.
- Teknik not: top, kedi şeridinin dışında (ekranın her yüksekliğinde) olabileceği için ayrı küçük bir pencerede çizilir. Fizik çekirdekte (test edilebilir), sprite kodla çizilir (Gemini gerekmez). Kedinin vuruşu `swat` klibinin tepe karesinde topa itme verir.
