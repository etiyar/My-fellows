# Kedi Masaüstü: Tasarım Belgesi

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Tarih: 8 Aralık 2026. Durum: Che onayladı (8 Aralık 2026). Son değişiklikler: göz kuralı düzeltildi, tuval 96x96 (önce 80x80), palet 32 renk.
Temel aldığımız proje: DeskLoaf (https://github.com/freakme83/deskloaf, kod MIT lisanslı).

## 1. Amaç ve neden

Che'nin iki kedisi, Hanım ve Refik, bilgisayar ekranında pixel art olarak yaşasın. Gerçek kedilere benzesinler, gerçek huylarıyla davransınlar. İkisi de her zaman ekranda olsun, hiçbiri dışarıda kalmasın. Çoğu zaman kendi işlerini yapsınlar, ara sıra birlikte oynasınlar, kovalasınlar, birbirlerini yalasınlar.

DeskLoaf bunu macOS'ta tek kedi için yapıyor. Biz aynı mantığı Windows'a (öncelik) ve KDE Linux'a (sonra) taşıyoruz. Üstüne iki kedi, mizaç sistemi, okşama ve modüler animasyon paketleri ekliyoruz.

## 2. Hedefler, hedef dışı, anti hedefler

**Hedefler**
- Windows 10 ve 11'de iki kedi aynı anda, görev çubuğunun üstünde, her zaman önde, tıklamayı geçirerek yaşar.
- Her kedinin değiştirilebilir bir mizaç kartı vardır. Mizaç, davranış sıklığını ve süresini belirler.
- Davranışlar ve animasyonlar kategoriler halinde modülerdir. Sonradan yeni paket ve davranış eklenir, kod değişmeden açılır.
- Okşama baştan vardır ve ayarlardan kapatılabilir.
- İki kedi de aynı ölçülebilir görsel standartta üretilir.
- Aynı çekirdek kod sonra KDE Plasma'da gerçek bir masaüstü öğesi gibi çalışır.

**Hedef dışı (şimdilik)**
- Uygulama çalışırken yapay zekâ kullanmak. Uygulama tamamen çevrimdışı çalışır.
- Pencerelerin üstünde yürüme, duvara tırmanma, sürükleyip fırlatma (sonraki aşama olabilir).
- Android (ileride ayrı aşama).
- GNOME Wayland desteği. Yalnızca X11 uyumluluk modu ile en iyi çaba.
- Uygulamayı başkalarına dağıtmak, imzalamak, mağazaya koymak.

**Anti hedefler (teknik olarak çalışsa bile başarısızlık sayılır)**
- Kediler Hanım ve Refik'e benzemiyorsa.
- Hanım'ın kör gözü herhangi bir karede yanlış tarafta görünüyorsa.
- İki kedi farklı stil, ölçek veya renk paletinde görünüyorsa.
- Kediler çalışmayı engelliyorsa: tıklamayı yutmak, odağı çalmak, tam ekran uygulamanın üstüne çıkmak.
- Uygulama bütün gün açıkken belirgin işlemci, bellek veya pil tüketiyorsa.
- Davranışlar robotik ve tekrar eden bir döngü gibi görünüyorsa.

## 3. Kediler (Che'nin anlattığı)

| | Hanım | Refik |
|---|---|---|
| Görünüm | Beyaz. Sol gözü kör. | Fotoğraflardan belirlenecek |
| Mizaç | Çok sakin, naz yapar, sevilmeyi çok sever | Enerjik, oradan oraya deli gibi koşar. Sakin anları var, sevilmeyi sever |
| Birlikte | Birbirlerini kovalar, oynaşır, birbirlerini yalarlar | |
| Ayrı | Hanım kenarda dinlenirken Refik koşturabilir; biri uyurken öbürü başka yerde olabilir | |

**Kamera açısı ve göz kuralı (fotoğraflarla doğrulandı, 8 Aralık 2026):**
- Yürüyüş klipleri tam yandan çizilir. Oturma ve dinlenme pozları DeskLoaf'taki gibi önden ya da dörtte üç açıdan çizilir.
- Hanım'ın kör gözü kendi solunda (doğrulandı):
  - **Sağa yürürken** izleyici kedinin sağ yanını görür, sağlam göz görünür.
  - **Sola yürürken** sol yanı görünür, kör göz görünür.
  - **Önden veya dörtte üç oturuşta** kör göz izleyicinin sağ tarafında görünür.
- Kalite kontrolündeki "kör göz doğru tarafta" maddesi bu tabloya göre denetlenir.

**Fotoğraflardan doğrulanacak:**
- Kör gözün görünüşü: kapalı mı, bulanık mı, farklı renkte mi?
- "Sol" Hanım'ın kendi solu mu?
- Refik'in renkleri ve desenleri.

Che fotoğraf ve birkaç video gönderecek.

## 4. Yaklaşımlar

| Yol | Özet | Artı | Eksi |
|---|---|---|---|
| **A. Rust: ortak çekirdek + platform kabukları (seçildi)** | Davranış, mizaç, paketler ve çizim tek çekirdekte. Win32 kabuğu ve KDE layer-shell kabuğu ayrı | Çok hafif, KDE'de gerçek yerel çalışma, Android'e mantık taşınabilir | Windows ilk sürümü C#'a göre biraz daha geç |
| B. C# / .NET (WinForms katmanlı pencere, Linux'ta Avalonia) | Windows'ta en hızlı başlangıç | Düşük risk Windows'ta | Avalonia Wayland olgun değil, KDE'de uyumluluk modunda kalınır, daha fazla bellek |
| C. Qt 6 | Tek kod Windows ve KDE | KDE ile iyi uyum | Ağır, Wayland'de tıklamayı geçirme sorunları bildirilmiş, LGPL takibi |

**Elenenler:**
- Godot: Oyun motoru olarak gereksiz ağır, sistem tepsisi yok.
- Tauri: Windows'ta tıklamayı geçirme sorunu açık (tauri issue #11461).

**Seçim:** Che en verimli ve en başarılı yolu seçmemi istedi. A seçildi, çünkü hem Windows önceliğini hem KDE'de yerel çalışmayı karşılayan tek yol bu. Bütün gün açık kalacak bir uygulamada kaynak tüketimi önemli. Kodu Claude yazacağı için Rust'ın öğrenme zorluğu Che'ye yük değil.

## 5. Mimari

### 5.1 Parçalar (Rust çalışma alanı)
- **`kedi-core`:** Platformdan bağımsız. Paket yükleme, animasyon oynatıcı, kedi başına davranış motoru, mizaç eşleme, ikili sahne buluşturucusu, sahne çizimi (RGBA tampona, en yakın komşu ölçekleme), ayarlar modeli. Birim testleri burada.
- **`kedi-win`:** Win32 kabuğu.
- **`kedi-kde`:** Linux kabuğu (sonraki aşama).
- **`kedi-ayarlar`:** Tepsiden açılan, mizaç kartı ve ayarlar penceresi. Öneri egui (eframe). Normal bir pencere olduğu için iki platformda da aynı kod çalışır.

### 5.2 Pencere modeli
- **İlk sürüm yalnızca ana monitörde çalışır (Claude'un kararı).** Çoklu monitörde kediler ana monitörde yaşar. Monitörler arası dolaşma sonraki bir seçenektir, çünkü farklı yükseklik, görev çubuğu ve DPI değerleri zemin çizgisi için ek kurallar gerektirir.
- Çalışma alanının (görev çubuğu hariç) altında geniş, saydam, kenarlıksız tek bir pencere olur. İki kedi aynı pencerede çizilir. Böylece üst üste binme ve önde olma sırası doğal çözülür.
- Pencere yüksekliği en büyük kedi boyutu artı pay kadardır. Tüm ekran yüksekliği değildir.

### 5.3 Windows ayrıntıları
- Hedef: x86_64 Windows 10 ve 11. "Windows ile başlat" ayarı vardır, varsayılan olarak açıktır.
- **Tuval (Che onayladı):** Her kedi için 96x96 piksel (ilk karar 80x80 idi, Refik 84 px boyunda olduğu için büyütüldü), zemin çizgisi y=94. Hanım oturunca 78 px, Refik 84 px boyunda. Hanım'ın 80x80 klipleri kenar boşluğu eklenerek 96x96 tuvale taşınır. Varsayılan ölçek 3x (32 inç QHD ekranda yaklaşık 6,5 cm), seçenek 2x ve 4x.
- **Piksel ölçeği:** Çizimler doğal pixel art çözünürlüğünde tutulur. Ekranda yalnızca tam sayı katlarıyla (2x, 3x, 4x) fiziksel piksel olarak büyütülür. Böylece %125 veya %150 Windows ölçeklemesinde pikseller eşit kalır. Boyut seçenekleri bu katlardan oluşur. Tuval ve kedi yüksekliği, Che'nin monitör çözünürlüğü ve ölçekleme ayarı öğrenildikten sonra deneme yarışmasında kesinleşir.
- Pencere stilleri: `WS_EX_LAYERED`, `WS_EX_TOPMOST`, `WS_EX_TOOLWINDOW` (Alt Tab'da görünmez), `WS_EX_NOACTIVATE` (odak çalmaz).
- Çizim: `UpdateLayeredWindow` ile önceden çarpılmış alfa.
- **Tıklama:** Varsayılan olarak `WS_EX_TRANSPARENT` açıktır, tıklamalar alttaki pencereye geçer. Okşama açıksa imleç konumu düşük sıklıkla yoklanır. İmleç bir kedinin görünür pikselinin üstündeyse `WS_EX_TRANSPARENT` kaldırılır, çıkınca geri konur. Okşama kapalıyken hiç yoklama yapılmaz.
- **Konum:** `GetMonitorInfo` ile `rcWork` kullanılır. `WM_DISPLAYCHANGE`, `WM_SETTINGCHANGE` ve `WM_DPICHANGED` mesajlarında yeniden yerleşir. Monitör başına DPI v2 bildirimi yapılır. Otomatik gizlenen görev çubuğunda kedi ekranın en altına oturur, ayarlardaki zemin kaydırma ile düzeltilebilir.
- **Tam ekran:** Ön plandaki pencere monitörü kaplıyorsa kediler gizlenir (ayardan kapatılabilir).
- **Tasarruf:** Ekran kilitliyken, ekran kapalıyken ve kediler gizliyken çizim durur. Zamanlayıcı ile 10–30 kare/sn çalışılır, vsync döngüsü yoktur.
- **Tepsi:** `tray-icon` crate. Menü: Duraklat/Devam, Gizle/Göster, Ayarlar, Her kedi için animasyon seçimi, Demo, Çıkış.
- **Sanal masaüstleri:** İlk sürümde kediler tek masaüstünde kalır.

### 5.4 KDE ayrıntıları (sonraki aşama)
- Wayland'de `wlr-layer-shell` ile alta sabitlenmiş, overlay katmanında bir yüzey açılır (smithay-client-toolkit). Tıklama geçirme `wl_surface.set_input_region` ile yalnızca kedi dikdörtgenlerine giriş vererek yapılır.
- X11 oturumunda veya yedek olarak: ARGB pencere, `_NET_WM_STATE_ABOVE`, XShape giriş bölgesi.
- Che'nin KDE sürümü ve oturum türü (Wayland mı X11 mi) o aşamada `echo $XDG_CURRENT_DESKTOP $XDG_SESSION_TYPE` ile doğrulanır.

## 6. Veri modeli

Her şey dosyadır. Kod, dosyalardan ne bulursa onu çalıştırır.

```
kediler/
  hanim/
    kedi.json            # ad, kimlik, mizaç değerleri, boyut
    paketler/
      temel/             # zorunlu
        runtime.json     # DeskLoaf biçimi: canvas, anchor, klipler, kareler
        sheets/*.png
      dinlenme/          # uyku, ekmek pozu (isteğe bağlı)
      ifadeler/          # esneme, gerinme (isteğe bağlı)
      okşanma/           # okşanma tepkisi, mırlama, sana bakma (isteğe bağlı)
      hareket/           # koşu, zoomies (isteğe bağlı)
  refik/ ...
ikili-sahneler/
  yalama-hanim-refik/    # iki kediyi tek karede gösteren birleşik klip
    sahne.json           # kim önde, başlangıç konumları, çıkış pozları
    sheets/*.png
davranislar/
  okşanma.json
  zoomies.json
  kovalamaca.json
  yan-yana-uyuma.json
  ...
ayarlar.json             # kullanıcı ayarları (uygulama veri klasöründe)
```

**Kurallar:**
- Paket biçimi DeskLoaf `runtime.json` sözleşmesiyle uyumludur, gerekli yerlerde genişletilir. DeskLoaf'un Python araçlarıyla üretilen paketler doğrudan kullanılabilir.
- Her paketin içi tamdır veya hiç yoktur. Eksik parçalı paket yüklenmez ve ayarlar penceresinde uyarı gösterilir.
- **Aynalama, kedi başına bir ayardır.** Hanım için kapalıdır, sağ ve sol klipler ayrı çizilir. Refik simetrikse açılabilir.

### 6.1 Mizaç kartı
Değerler 0–100 arasıdır ve kaydırıcılarla değiştirilir:
- Enerji
- Uykuculuk
- Oyunculuk
- Sevilme isteği / naz
- Diğer kediye ilgi
- Zoomies sıklığı

Hazır şablonlar vardır, örneğin "Sakin, nazlı" ve "Enerjik, deli". Hanım ve Refik ilk değerlerini Che'nin anlatımından alır, Che sonra ayarlar.

Mizaç, davranış parametrelerine **tek bir eşleme tablosuyla** çevrilir. Bu parametreler: bekleme süreleri, davranış ağırlıkları, yürüme hızı, okşanma tepkisinin süresi, ikili sahne teklif etme ve kabul etme olasılığı. Eşleme tablosu da bir dosyadır ve ayarlanabilir.

### 6.2 Davranış modülü
Her davranış dosyası şunları tanımlar:
- Gereken paketler ve klipler. Eksikse davranış kendiliğinden kapanır.
- Başlama koşulu: hangi durumdan başlar, diğer kedi nerede, bekleme süresi.
- Ağırlık ve mizaç etkisi: hangi mizaç değeri ağırlığı artırır ya da azaltır.
- Adımlar: hangi klip, kaç döngü, nereye yürü, bittiğinde hangi duruma dön.

Davranışlar ayarlar penceresinden tek tek açılıp kapatılabilir. İlk sürümde modül biçimi basit bir durum ve adım listesidir. Betik dili yoktur.

### 6.3 İki kedi
- Her kedinin kendi davranış motoru vardır ve kediler varsayılan olarak bağımsızdır.
- **Buluşturucu:** Bir kedi ikili sahne teklif eder. Diğer kedi kendi durumuna, mizacına ve bekleme süresine göre kabul eder ya da reddeder. Kabul ederse ikisi sahnenin tanımladığı konumlara yürür, sahneye kilitlenir, sahne oynar ve ikisi serbest kalır.
- **Kovalamaca ve oyun:** Her kedinin kendi klipleriyle, buluşturucunun yönettiği hareketle yapılır.
- **Yalama gibi temas sahneleri:** İki kedi hizalandığında birleşik klibe geçilir. Bu sahneler en sona bırakılır.
- Kim önde çizilecek, sahne dosyasında yazar. Bağımsız hareketlerde ekrana göre sabit bir kural uygulanır, örneğin son hareket eden önde.

### 6.4 Okşama
- İmleç kedinin üstünde belirli bir süre gezerse okşanma tepkisi oynar: mırlama, başını sürtme. Tepkinin süresi ve sıklığı mizaca bağlıdır.
- Tıklayınca kedi sana bakar.
- Bunlar ayarlardan kapatılabilir. Kapalıyken pencere her zaman tıklamayı geçirir.

## 7. Görsel üretim hattı

1. Che fotoğrafları ve videoları gönderir. Fotoğraflar özeldir, depoya girmez. Konum bilgisi (EXIF) silinir.
2. Claude her kedi için bir kimlik özeti yazar, Che onaylar.
3. **Deneme yarışması.** Hanım'ın oturma ve sağa yürüme klipleri üç yolla üretilir:
   - (a) Nano Banana 2.1
   - (b) GPT Image 2.5 veya 2.6
   - (c) PixelLab

   Ana karakter (a) ya da (b) ile çizilir. Hareketler kare kare üretilir. Hepsi ortak bir ızgaraya oturtma ve palet adımından geçer. Claude her araç için prompt hazırlar, Che üretip sonuçları gönderir. Sonuçlar kalite listesiyle puanlanır, kazanan yöntem iki kedi için de kullanılır.
4. Her klip tek tek üretilir. Sıradakine geçmeden önce GIF ve kalite raporuyla Che'nin onayı alınır. Bu, DeskLoaf'un onay kapıları kuralıdır.
5. Kalibrasyon ve paketleme DeskLoaf'un Python araçlarıyla yapılır. Bunlara palet, ızgara ve göz tarafı kontrolleri eklenir.

**Kalite standardı (her klip bundan geçer):**
1. İki kedi için aynı tuval boyutu, aynı zemin çizgisi ve aynı bağlantı noktası.
2. Tek piksel ölçeği. Izgaraya oturtmadan sonra karışık ızgaralı kare yok.
3. Ortak palet, en fazla 32 renk (Che onayladı; Hanım tek başına 18 renk kullanıyor). Aynı dış çizgi kuralı. Palet dışı renk yok.
4. Ana karaktere göre kimlik kontrolü. Hanım'ın kör gözü karelerin %100'ünde doğru tarafta. Hanım'da aynalanmış kare yok.
5. Döngü geçişi: son kareden ilk kareye fark, ortalama kare farkından büyük değil. Yinelenen kare yok.
6. Yürüyüşte yere basan pati, basma süresi boyunca 0 piksel kayıyor.
7. Tek kare görünüp kaybolan yalnız piksel yok.
8. Açık ve koyu arka planda temiz alfa kenarı, hale yok.
9. Gerçek masaüstü boyutunda en az 3 döngü izleme testi.
10. İkili sahnelerde iki kedi de 1–3. maddeleri ayrı ayrı geçiyor ve iç içe kesilme yok.

Eşik değerler deneme yarışmasında kalibre edilir.

**Üretim sırası (her iki kedi için):**
1. Temel paket: oturma, sağa yürüme, sola yürüme.
2. Okşanma paketi.
3. Dinlenme paketi.
4. Refik için hareket paketi (zoomies).
5. İfadeler paketi.
6. Kovalamaca (ayrı kliplerle).
7. Yalama (birleşik klip).

## 8. Aşamalar

| Aşama | İçerik | Bitiş ölçütü |
|---|---|---|
| **0. Hazırlık** | Fotoğraflar, kimlik özetleri, deneme yarışması, kalite eşikleri | Kazanan yöntem ve onaylı iki ana karakter |
| **1. Windows iskeleti** (0 ile paralel) | `kedi-core` ve `kedi-win`. Kodla üretilmiş geçici test sprite'larıyla iki kedi, tepsi, okşama, tam ekranda gizlenme, çoklu monitör | Che'nin bilgisayarında bütün gün sorunsuz çalışır |
| **2. Gerçek kediler** | Temel ve okşanma paketleri, mizaç kartı, ayarlar penceresi, kalıcı ayarlar | Hanım ve Refik ekranda kendileri gibi davranır |
| **3. Zenginleşme** | Dinlenme, hareket, ifadeler, kovalamaca, son olarak yalama | Her paket onaylı |
| **4. KDE** | `kedi-kde` kabuğu | KDE Plasma'da aynı deneyim |
| **5. İleride** | Android, pencere üstünde yürüme, sürükleme | Ayrıca planlanır |

## 9. Kurulum, derleme, dağıtım
- Kod Che'nin GitHub hesabında bir GitHub deposunda tutulur. Fotoğraflar ve reddedilen taslaklar depoya girmez.
- Windows exe'si bulut oturumunda çapraz derlenir (`cargo-xwin` veya GitHub Actions Windows çalıştırıcısı) ve Che'ye gönderilir.
- İmzasız exe ilk açılışta SmartScreen uyarısı verir. Bu kişisel kullanım için kabul edilir.
- Yoko'nun görselleri depoya ve teslim edilen uygulamaya girmez (lisansı yeniden dağıtıma izin vermiyor). İskelet testleri kodla üretilmiş geçici çizimlerle yapılır.

## 10. Açık bilgiler (yeni sohbette sorulacak)
- Öğrenildi: 2560x1440, %100 ölçek, görev çubuğu altta (yaklaşık 48 px), monitör ViewSonic VA3209-QHD 32 inç. Monitör sayısı teyit edilmedi, ilk sürüm zaten yalnızca ana monitörde çalışır.

## 11. Kısıtlar
- Bulut oturumunda Windows yok. Gerçek testleri Che kendi bilgisayarında yapar ve geri bildirim verir.
- Claude bu oturumda görsel üretemez. Üretimi Che seçilen araçta yapar.
- Görsel araçlarına fotoğraf yüklemek, fotoğrafları o şirkete göndermek demektir. Ücretli API veya eğitimi kapalı hesap kullanılır.
- Çalışma kuralı: gereksiz maliyetten kaçınılır. Rutin araştırma ve kontroller daha ucuz modelli ajanlarla yapılır.

## 12. Yapımcıya bırakılanlar
- Crate seçimlerinin ayrıntısı. Önerilenler: `windows` crate, `tray-icon`, `tiny-skia` veya doğrudan piksel kopyalama, `egui`, `serde`.
- Kare hızı ve imleç yoklama sıklığının tam değerleri. Hedef: boşta %1 altı işlemci.
- Mizaç eşleme tablosunun ilk sayıları. Hedef: Hanım belirgin biçimde sakin, Refik belirgin biçimde hareketli görünmeli. Che'nin geri bildirimiyle ayarlanır.
- Ayarlar penceresinin düzeni. Gerekirse taslak gösterilir.
- Test sprite'larının görünüşü.
