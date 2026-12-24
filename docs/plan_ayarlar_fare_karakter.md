# Plan: ayarlar, fare oyunları, karakter, ileride bakım ve aksesuar (9 Aralık 2026)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Che'nin isteği: eğlenceli olsun, sinir bozmasın, her şey ayarlardan kapatılabilsin. Menü estetik ve verimli olsun.

## 1. Mimari kural
- Ayarlar çekirdekte (`kedi-core`, `Settings` yapısı, serde JSON). Kabuklar (Windows, sonra KDE) yalnız arayüzü çizer ve değeri çekirdeğe yazar.
- Dosya: `kedi_ayarlar.json`, exe yanında. `version` alanı olsun (ileride göç için). Eksik alan varsayılana düşer.
- Her davranışın ayarı: açık/kapalı, sıklık (seyrek, normal, sık), kedi başına. Ana şalter: "Fare oyunları".
- Yeni davranış eklemek = tek satır ayar + tek satır menü. Test modundan tetiklenebilir olmalı.

## 2. Menü ve ayarlar paneli
- Sağ tık menüsü kısa kalır: Duraklat, Gizle, Boyut, Ayarlar..., Test, Çıkış.
- Sürgü gerektiren şeyler (karakter) yerel menüye sığmaz, bu yüzden "Ayarlar..." ayrı bir panel penceresi açar.
- Panel aşamaları: (a) ilk sürüm: düzenlenmiş yerel menü, onay kutuları ve hazır profiller, (b) sonra piksel stilli kendi çizdiğimiz panel (kedilerin dünyasıyla uyumlu, sürgülü, aynı çizim koduyla; KDE'de de aynı mantık). WebView2 ile HTML panel de olur ama ek bağımlılık getirir, önermiyorum.
- Tepsi simgesine sol tık: ayarlar panelini açar (sonraki aşamada).

## 3. Fare oyunları (hepsi ayarlı, varsayılan "seyrek")
1. İlgi: imleç yakında ve hareket ediyorsa kedi döner, oturup izler. Fare durunca ilgisini kaybeder. Yalnız kod.
2. Pati vurma: imleç kedinin üstünde ya da yanında, hızlı geçince iki arka ayak üstünde pati vurur (`swat`).
3. Sinsi pusu: kedi alçak yürüyüşle yaklaşır, pusuda bekler (kıç sallama), zıplar (`crouch_walk`, `stalk_wait`, `pounce`).
4. Yakala ve kaç: zıplayıp imlecin üstüne konar, sonra koşarak öbür tarafa gider (`run`).
5. İmleci ağzında kaçırma (deneysel, varsayılan kapalı): kedi imleci gerçekten taşır (`SetCursorPos`). Güvenlik: en fazla 3 saniye, kullanıcı fareyi hareket ettirirse hemen bırakır, tam ekran ya da oyun varsa hiç çalışmaz.
- Ortak kurallar: bekleme süresi (aynı oyun en az birkaç dakikada bir), tam ekran algısında kapalı, uyku ve okşama her zaman önce gelir.
- Yeni klipler: `run`, `swat`, `crouch_walk`, `stalk_wait`, `pounce`. Her kedi için sağ ve sol.

## 4. Karakter
- Çekirdekte 6 alan zaten var: enerji, uykulu, oyuncu, yapışkan (neediness), sosyal, çılgınlık (zoomies). Hanım şu an "sakin nazlı", Refik "enerjik deli".
- Ayarda her kedi için bu alanlar sürgü olur, ayrıca hazır profiller: sakin nazlı, enerjik deli, dengeli, tembel, hareketli.
- Fare oyunlarının sıklığı "oyuncu" ve "enerji" değerlerinden etkilenir. Hanım daha çok izler, Refik daha çok pusuya yatar.
- Ritim (isteğe bağlı, sonra): sabah hareketli, öğleden sonra uykulu.
- Hanım'ın kör sol gözü: isteğe bağlı küçük ayrıntı, fareyi sol tarafından geç fark etmesi.

## 5. Bakım ve aksesuar (ileride, şimdiden hazırlık)
- Karar yönü: 3D değil, 2D piksel katman. 3D model piksel çizimimizle uyuşmaz, kediler farklı bir stile geçerdi.
- Aksesuar (gözlük, korsan yaması, takı, tasma, fiyonk) kedi karesinin üstüne çizilen ayrı bir piksel katmanıdır. Her kare için bir çapa noktası (baş, göz, boyun) tutulur, aksesuar o noktaya konur. Sol yönlü kareler çapaları aynalar.
- Çapalar elle girilmez: göz ve kulak pikselleri koddan bulunabilir (uyku karelerinde göz pikselini zaten buluyoruz). Paketleyici (`paketle.py`) ileride her klip karesi için çapa tablosu üretir.
- Aksesuar çizimi: bir aksesuar için görünüm başına bir sprite (önden, yandan), sol yön aynadan. Yürürken baş inip kalktığı için konum kare başına çapadan gelir, aksesuarı her kareye ayrı çizmek gerekmez.
- Hanım'ın korsan yaması: kör sol gözün üstüne. Sağa bakan karelerde sol göz görünmez, orada yalnız bant çizgisi görünür. Yama önden ve sola bakan karelerde tam görünür.
- Bakım (tarak, mama, su): ceza yok, kedi hiçbir zaman "açlıktan" kötü olmaz. Tamamen isteğe bağlı, varsayılan kapalı.
- Ayar dosyasında şimdiden boş `inventory` ve `accessories` alanları.
- Şimdiki kural: klip karelerinde baş hep aynı tuval ve zemin hizasına göre çizilsin (zaten öyle), böylece çapa bulmak kolay kalır.

## 6. Sıra (öneri)
1. Ayarlar çekirdeği, kalıcılık, menü yeniden düzeni (kod ve test).
2. Karakter sürgüleri ve profilleri (kod, menüde profil seçimi).
3. Koşma klipleri, iki kedi (Gemini turu, köprüsüz döngü).
4. İlgi ve pati vurma (kod, `swat` klibi).
5. Pusu klipleri, zıplama ve yakalama, sonra deneysel imleç taşıma.
6. Piksel stilli ayar paneli.
7. Bakım ve aksesuarlar.
- Araya girenler: uyku nefesi toplu güncellemesi, iki kedinin oran ve renk uyumu incelemesi, Refik'in kenarda gerinmesi (bkz. ileri_ozellikler.md).


## Durum (9 Aralık 2026)
- Adım 1 (ayarlar çekirdeği ve menü) ve adım 3 (koşma klipleri, her iki kedi) bitti. Adım 4 kodu yazıldı (fare ilgisi, imleçle pati vurma), Che'nin denemesi bekleniyor. Adım 2 (karakter sürgüleri) kodlandı, derleme ve deneme bekleniyor. Adım 6 (piksel stilli panel) kodlandı. Sıradaki: yeni klipler gerektiren işler (adım 5) ve bakım ve aksesuarlar (adım 7).
