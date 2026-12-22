# My Fellows

*Kedi Masaüstü: masaüstü evcil hayvanları*

> **Kendi evcil hayvanını** masaüstüne piksel sanatı olarak koy. Hanım ve Refik, benim iki kedim, çalışan örnek.

*English: [README.md](README.md)*

<p>
<img src="docs/img/Hanim_oturma_onizleme_acik.gif" width="192" alt="Hanım oturuyor">
<img src="docs/img/Refik_oturma_onizleme_acik.gif" width="192" alt="Refik oturuyor">
</p>

Küçük bir masaüstü evcil hayvan uygulaması ve kendininkini yapman için bir rehber. **Kendi** hayvanının (kedi, köpek, tavşan, dört ayaklı ve biraz sabırlı her şey) fotoğraflarından bir görsel üreticiyle piksel animasyon şeritleri üretirsin, bir paketleme betiği çalıştırırsın, hayvan ekranın altında yürür, oturur, uyur, imlecinle ve oyun topuyla oynar. Motor genel: bulduğu her hayvan klasörünü oynatır ve her hayvanın yalnızca sahip olduğu klipleri kullanır, ilk hayvan için iki klip yeter.

Hanım ve Refik tam örnek olarak duruyor: tüm komutlar, araçlar ve kararlarla birlikte, bitmiş bir hayvanın neye benzediğini görebilirsin.

**Buradan başla: [rehber/](rehber/README.md), kendi hayvanını yapma rehberi (İngilizce).**

## İndir ve çalıştır (Windows 10/11, 64 bit)

1. [Releases](https://github.com/etiyar/My-fellows/releases/latest) sayfasından son `KediMasaustu-...-windows-x64.zip` dosyasını indir.
2. Önce zip'i çıkar (sağ tık, Tümünü ayıkla).
3. `KediMasaustu.exe` dosyasına çift tıkla. Hanım ve Refik görev çubuğunda gezer, ayarlar tepsideki simgede.

Kurulum ve ek program gerekmez. Exe imzalı değil: Windows "Bilgisayarınızı korudu" derse Ek bilgi, sonra Yine de çalıştır.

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

- İstediğin sayıda hayvan. Her birinin kendi görünümü, mizacı ve ayar sayfası var. Yeni bir hayvan klasörü ekle, görünsün. Panelden tek tek kapatıp açabilirsin.
- Boşta davranışlar: yürüme, oturma, göz kırpma, gerinme, esneme, yuvarlanma, farklı pozlarda uyuma.
- Fareyle oyun, hepsi isteğe bağlı: okşama, imlece pati atma, sinsi yaklaşıp atlama.
- Sol tuşla tutup kaldırma, sallama, fırlatma ve yere bırakma. Ağırlık, salınım ve düşüş gerçek fiziğe uyar.
- İmleçle tutup bırakabildiğin oyun topu. En yakın kedi koşup topa vurur.
- Ayar paneli ve tepsi menüsü. Her davranış kapatılabilir ya da azaltılabilir, bıktırmaz.
- Geliştiriciler için süreleri kısaltan ve günlük yazan test modu.

## Durum

Erken alfa, geliştirilmeye devam ediyor. Windows kabuğu çalışıyor. Avcılık ve oyun topu yeni eklendi ve ayarlanıyor. Sola bakan klipler şimdilik sağa bakanların aynalaması, bu yüzden Hanım'ın kör gözü yanlış tarafta görünebiliyor. Çekirdek platformdan bağımsız Rust, KDE Plasma kabuğu planlı. Şimdilik yalnızca Windows.

## Kendi hayvanını yap

Kısaca: `pamuk.pet.json` yaz (ad, mizaç, simge renkleri), bir kimlik sayfası ve birkaç klip üret, her sayfaya `python3 kod/araclar/sheet_cikar.py` çalıştır, sonra `python3 kod/araclar/paketle.py`, sonra uygulamayı başlat. Bölümler [rehber/](rehber/README.md) içinde; [pet.json şablonu](rehber/sablon/pet.json) ve boşlukları doldurulan [komutlar](rehber/sablon/prompt-klip.md) de var. Rehberin her adımını henüz ikinci biri denemedi, çalışmayan bir adım olursa issue aç.

## Çalıştırma (Windows)

Rust ve Visual Studio C++ Build Tools kur, `kod\build.bat` dosyasını çalıştır, `kod\dagitim\KediMasaustu.exe` ile başlat. Ayrıntı: [kod/OKU_BENI.md](kod/OKU_BENI.md).

## Teşekkür

**Teşekkürler DeskLoaf.** Bu proje, freakme83'ün [DeskLoaf](https://github.com/freakme83/deskloaf) projesinden ilham aldı: macOS için bir masaüstü hayvanı ve kendi hayvanını yapman için yol gösteren bir skill. Hayvanın fotoğraflarını masaüstü arkadaşına çevirme fikri ve bunu her adımda onayla yürütme düzeni, [SKILL.md](SKILL.md) dosyasını ve `kod/araclar/dogrula.py` denetimlerini şekillendirdi. Mac kullanıyorsan mutlaka dene. Buraya DeskLoaf'tan kod, metin ya da görsel alınmadı.

## Lisanslar

Kod MIT, kedi görselleri CC BY-NC 4.0. Ayrıntı için [LICENSE](LICENSE), [LICENSE-ART.md](LICENSE-ART.md) ve [NOTICE.md](NOTICE.md).
