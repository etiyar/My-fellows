# Etkileşim ve gelecek planı (17 Aralık 2026)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Durum: plan. Hiçbiri kodlanmadı.

## Teknik sınır (önemli)

Canlı duvar kağıdı dokunmayı ana ekran uygulamasından (launcher) alır. Launcher uzun basmayı (düzenleme menüsü), sürüklemeyi ve kaydırmayı kendisi tüketir. Duvar kağıdına yalnızca **kısa dokunuş** (`COMMAND_TAP`) ve sayfa kaydırma bilgisi (`onOffsetsChanged`) gelir. Bu yüzden basılı tutma ve sürükleme ana ekranda yapılamaz. Ayar uygulamasının kendi ekranında (önizleme) ise tam dokunma var: orada sürükleme ve uzun basma çalışır.

## 1. Dokunmayı çoğaltmak (kod yeter, çizim gerekmez)

Şu an: kediye dokunmak okşama, uyuyan kediyi uyandırma.

| Hareket | Tepki |
| --- | --- |
| İki kez hızlı dokunma (kediye) | Sıçrar, oyuna davranır (top varsa topa koşar) |
| Üç kez hızlı dokunma | Koşuşturma (şarj şokundaki mod) |
| Çok sık dokunma (5 kez, 2 saniyede) | Huzursuz olur: kuyruk sallar, uzaklaşır, bir süre dokunmaya tepki vermez |
| Boş bir yere dokunma | Kediler o yöne bakar, yakın olan gidip koklar ya da pati atar (lazer noktası gibi) |
| Objeye dokunma | Yatağa dokunursan uyumaya gider, mama kabına dokunursan yemeye gider, topa dokunursan topla oynar, kelebeğe dokunursan kovalar |
| Ekranın üst kısmına dokunma | Kediler başlarını kaldırıp yukarı bakar (ileride tırmanma için kapı) |
| İki kedinin arasına dokunma | Kediler birbirine selam verir ya da oyun kavgası başlatır |

Teknik: motora dokunma sıklığı sayacı, kedi/obje/boş vurma ayrımı. Çekirdekte `Cat::touch`'a gesture bilgisi eklenir. Tahmini iş: küçük, 1 sürüm.

## 2. Telefonu kullanan etkileşimler

- **Sallama** (ivmeölçer, izin gerekmez): kediler korkup sıçrar, tüyleri kabarır (şok klibini ya da yeni bir "korktu" klibini kullanır).
- **Ana ekran sayfası kaydırma** (`onOffsetsChanged`): kediler kaydırma yönüne bakar ya da koşar, uyuyan kedi uyanır.
- **Eğme** (yerçekimi sensörü): kediler eğim yönüne doğru kayar ya da dengesini ayarlar. Eğlenceli ama pil ve titreşim ayarı ister, sonraya.
- Şarj, saat, pil zaten var. Ekran açma kilidi ve bildirim ayrı izin ister, önermiyorum.

Hepsi ayarlarda anahtar olarak açılıp kapanır.

## 3. Objelerin yerini değiştirmek

Ana ekranda sürükleme olmadığı için yer değiştirme **ayar uygulamasındaki önizlemede** yapılır: objeyi sürükle, bırak, konum kaydedilir (kedilerin hareket alanında yatay konum). Ana ekranda objeye dokunmak "kediler oraya gider" tepkisi verir. İkinci yol: ana ekranda objeye dokun (seçildi, hafif zıplar), sonra boş bir yere dokun, obje oraya kayar. Bence önce önizlemede sürüklemeyi yapalım, ikincisi gerekirse eklenir.

Teknik: obje konumları ayarlara yazılır (`Prefs`, motor `Engine::new`), nesne motoru yatay konumu ayarlardan okur. Tahmini iş: orta, 1 sürüm.

## 4. Gelecek: tırmanma ve kaydırak

Şimdiki motor kedileri yalnızca yerde yürütüyor (Ejderya'nın uçuşu ayrı bir mekanizma). Dikey dünya yeni bir iş.

Aşamalar:
1. **Platform kavramı:** ekranda raf, tırmanma ağacı gibi yatay yüzeyler (konum ve genişlik veriyle tanımlı, tıpkı objeler gibi). Kedi platformun üstünde yürür.
2. **Zıplama:** yerden platforma `jump_up`, platformdan yere `jump_down` klipleri. Yeni çizim: yan görünümde zıplama (sağ ve sol, her kedi için). Hanım'ın sağ ve sol ayrı çizimi şart.
3. **Tırmanma ağacı:** birkaç basamaklı platform, kedi basamaklardan çıkıp tepede oturur, uyur.
4. **Kaydırak:** eğik yüzey, kedi `slide` klibiyle kayar, kayarken yönü değişmez. Eğim yüzeyi için yeni zemin mantığı.
5. **Ekranın üstü:** ana ekran simgeleri nedeniyle kedilerin "üstte" durması simgelerin üstünü örter. Platformlar şeffaf alanlarda, kullanıcı yerini seçebilmeli.

Çizim ihtiyacı: jump_up, jump_down (4 sayfa), slide (4 sayfa), oturma ve uyuma pozunun platformda doğru zemin çizgisiyle çalışması. Motor işi: büyük, birkaç sürüm.

## 5. Önerilen sıra

1. **0.3.1:** şarj şoku gecikmesi düzeltmesi (hazır).
2. **0.4.0:** dokunma hareketleri (iki ve üç kez dokunma, boş yere dokunma, objeye dokunma, çok sık dokunma). Sallama ve sayfa kaydırma tepkisi.
3. **0.5.0:** obje yerini önizlemede sürükleyerek değiştirme.
4. Windows v0.4.0: Android'deki tüm özellikleri masaüstüne taşıma.
5. **0.6.0 ve sonrası:** platform, zıplama, tırmanma ağacı, kaydırak.

Her adım tek sürümde toplanır, ayarlarda anahtarı olur.
