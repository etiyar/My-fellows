# My Fellows

*Kedi Masaüstü: masaüstü kedileri*

> Gerçek kedilerim Hanım ve Refik, masaüstünüzde piksel sanatı olarak yaşıyor.

*English: [README.md](README.md)*

<p>
<img src="docs/img/Hanim_oturma_onizleme_acik.gif" width="192" alt="Hanım oturuyor">
<img src="docs/img/Refik_oturma_onizleme_acik.gif" width="192" alt="Refik oturuyor">
</p>

Küçük bir masaüstü evcil hayvan uygulaması. Kediler ekranın altında yürür, oturur, gerinir, esner, uyur, fare imlecinle ve bir oyun topuyla oynar. Aynı zamanda **kendi hayvanının fotoğraflarından kendi masaüstü evcil hayvanını yapman için çalışan bir örnek**: animasyon sayfaları için bir görsel üretici, davranış için küçük bir Rust motoru kullanıyor. Tüm komutlar, araçlar ve kararlar bu depoda, kendi kedin, köpeğin ya da tavşanınla aynı yolu izleyebilirsin.

## Çalışırken

Gerçek uygulamadan, Windows masaüstünde kaydedildi. Kediler görev çubuğunun üstünde gezer.

| Sinsi yaklaşma ve atlama | Top oyunu |
|:--:|:--:|
| <img src="docs/img/demo_stalk_pounce.gif" width="420"> | <img src="docs/img/demo_ball.gif" width="320"> |
| Refik imleci fark eder, sinsice yaklaşır ve atlar. | Bırakılan topu fark eder, yürüyüp ona vurur. |

| Birlikte | Gerinme |
|:--:|:--:|
| <img src="docs/img/demo_together.gif" width="350"> | <img src="docs/img/demo_stretch.gif" width="350"> |
| Hanım yuvarlanır, Refik selam vermeye gelir. | Hanım güzelce gerinir. |

> **Hanım hakkında bir not.** Gerçek Hanım'ın sol gözü görmüyor. Bu bilerek böyle, çizim hatası değil: önden pozlarda o göz kapalı çizili, sağa bakarken de uzak tarafta kaldığı için görünmez.

Diğer klipler için [İngilizce README](README.md) sayfasındaki tablolara bak.

## Özellikler

- Her biri kendi mizacı ve enerjisi olan iki kedi, her biri sakin ya da hareketli yapılabilir.
- Boşta davranışlar: yürüme, oturma, göz kırpma, gerinme, esneme, yuvarlanma, farklı pozlarda uyuma.
- Fareyle oyun, hepsi isteğe bağlı: okşama, imlece pati atma, sinsi yaklaşıp atlama.
- İmleçle tutup bırakabildiğin oyun topu. En yakın kedi koşup topa vurur.
- Ayar paneli ve tepsi menüsü. Her davranış kapatılabilir ya da azaltılabilir, bıktırmaz.
- Geliştiriciler için süreleri kısaltan ve günlük yazan test modu.

## Durum

Erken alfa, geliştirilmeye devam ediyor. Windows kabuğu çalışıyor. Avcılık ve oyun topu yeni eklendi ve ayarlanıyor. Sola bakan klipler şimdilik sağa bakanların aynalaması, bu yüzden Hanım'ın kör gözü yanlış tarafta görünebiliyor. Çekirdek platformdan bağımsız Rust, KDE Plasma kabuğu planlı. Şimdilik yalnızca Windows.

## Çalıştırma (Windows)

Rust ve Visual Studio C++ Build Tools kur, `kod\build.bat` dosyasını çalıştır, `kod\dagitim\KediMasaustu.exe` ile başlat. Ayrıntı: [kod/OKU_BENI.md](kod/OKU_BENI.md).

## Lisanslar

Kod MIT, kedi görselleri CC BY-NC 4.0. Ayrıntı için [LICENSE](LICENSE), [LICENSE-ART.md](LICENSE-ART.md) ve [NOTICE.md](NOTICE.md).
