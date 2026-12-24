# Animasyon Planı ve PixelLab Hak Bütçesi

> Archived 24 December 2026. A record from the start of the project, not the current process.

Tarih: 8 Aralık 2026. Başlangıçta kalan hak: 39 (deneme hesabı, 40 haktan 1'i kullanılmıştı).

## Ölçülen maliyet
- PixelLab'da 80x80 boyutunda 8 karelik "Animate with Text" ya da "Interpolate" çalıştırması **1 hak** harcıyor.
- Web sitesindeki "Create image Pro" 10 hak harcıyor. **Kullanılmayacak.** Duran pozları Nano Banana ile çizeceğiz.
- PixelLab web sitesindeki animasyon araçları ücretsiz hesapta kapalı. Bu yüzden Pixelorama editörü kullanılıyor.

## Araç kuralı: neyi kim yapar
| İş | Araç | PixelLab hakkı |
|---|---|---|
| Ana karakter ve duran pozlar (oturma, ekmek, uyku, sırtüstü yatma) | Nano Banana | 0 |
| Pozun değişmediği küçük hareketler (nefes, göz kırpma, kulak oynatma, kuyruk ucu) | Kod | 0 |
| Pozun değiştiği hareketler (yürüme, koşma, gerinme, esneme, yuvarlanma) | PixelLab | 1 deneme = 1 hak |
| Döngüsü kapanmayan klipleri onarma | PixelLab Interpolate | 1 |
| Sola bakan klipler (Hanım) | Sola bakan ana poz Nano Banana ile, hareket PixelLab ile | 1 |
| Sola bakan klipler (Refik) | Aynalama (desen simetrik sayılır, Che onaylarsa) | 0 |

## Klip listesi ve bütçe
Her klip için ilk deneme ve en fazla 2 tekrar hakkı ayrıldı.

| # | Kedi | Klip | Kaynak | İlk deneme | Tekrar payı |
|---|---|---|---|---|---|
| 1 | Hanım | Sağa yürüme | PixelLab | 1 | 2 |
| 2 | Hanım | Sola yürüme | PixelLab | 1 | 2 |
| 3 | Hanım | Sağa koşma (kovalamaca) | PixelLab | 1 | 1 |
| 4 | Hanım | Sola koşma | PixelLab | 1 | 1 |
| 5 | Hanım | Gerinme | PixelLab | 1 | 1 |
| 6 | Hanım | Sırtüstü yuvarlanma (okşanma) | PixelLab | 1 | 1 |
| 7 | Hanım | Esneme | PixelLab | 1 | 1 |
| 8 | Refik | Sağa yürüme (sola aynalama) | PixelLab | 1 | 2 |
| 9 | Refik | Koşu ve zoomies (sola aynalama) | PixelLab | 1 | 2 |
| 10 | Refik | Gerinme | PixelLab | 1 | 1 |
| 11 | Refik | Sırtüstü yuvarlanma | PixelLab | 1 | 1 |
| 12 | Refik | Esneme | PixelLab | 1 | 1 |
| 13 | Refik | Pati ile oyun | PixelLab | 1 | 1 |
| 14 | İkisi | Yalama (birleşik sahne) | PixelLab | 1 | 2 |
| 15 | İkisi | Birlikte oynaşma | PixelLab | 1 | 1 |
| | | **Toplam** | | **15** | **20** |

İlk denemeler ve tekrar payı birlikte 35 hak ediyor, 4 hak yedekte kalıyor.

Kodla yapılacaklar (hak harcamaz): iki kedi için oturma nefesi ve göz kırpma, uyku nefesi, ekmek pozunda nefes, kuyruk ucu, kulak oynatma ve okşanırken gözleri kapatma.

## Kurallar
- Bir klip 3 denemede tutmazsa durulur ve Che'ye sorulur.
- Her denemenin ham dosyası `uretim\ham\` klasörüne kaydedilir.
- Kalan hak her oturum sonunda bu dosyaya yazılır.

## Harcama kaydı
| Tarih | Klip | Araç | Hak | Sonuç |
|---|---|---|---|---|
| 8 Aralık | Hanım sağa yürüme, deneme 1 (Che) | Animate with Text | 1 | Döngü kopuk |
| 8 Aralık | Hanım sağa yürüme, deneme 2 | Animate with Text | 1 | Döngü kopuk (geçiş 1,7 kat) |
| 8 Aralık | Hanım sağa yürüme, deneme 3 | Interpolate (ilk ve son kare aynı) | 1 | **Onaylandı** |
| 8 Aralık | Hanım sola yürüme | Kod (aynalama ve göz düzeltme) | 0 | **Onaylandı** |
| 8 Aralık | Hanım sağa koşma, deneme 1 | Interpolate | 1 | Koşmadı, yürüdü |
| 8 Aralık | Hanım sağa koşma, deneme 2 | Animate with Text | 1 | Koşmadı, yürüdü. Karar önerisi: Hanım kovalamacada hızlandırılmış yürüyüş kullanır |
| 8 Aralık | Hanım gerinme | Animate with Text | 1 | Onay bekliyor (çömelip arkayı kaldırma) |
| 8 Aralık | Refik sağa yürüme (96x96, 5 yeni kare) | Interpolate | 1 | Reddedildi: topal gibi görünüyor, gövde kareler arasında kayıyordu (Che) |
| 8 Aralık | Refik sağa yürüme v2 (96x96, 7 yeni kare, "in place, body stays centered") | Interpolate | 2 | Reddedildi: kedi yürüyüşü gibi değil (Che) |
| 9 Aralık | Refik sağa yürüme, Hanım'ın onaylı yürüyüşü örnek | Animation to Animation | 1 | Başarısız: 4 karenin 3'ü beyaz Hanım |

Kalan hak: 29.

96x96 tuvalde Interpolate: 5 yeni kare 1 hak, 7 yeni kare 2 hak. Yeni kare sayısı yalnızca tek sayı olabiliyor.

Öğrenilenler: 8 kare 1 hak, 12 kare 2 hak. Interpolate'te ilk ve son kare aynı olunca döngü kapanıyor ama hareket o pozun içinde kalıyor (yürüme pozundan koşu çıkmaz).

## Revizyon
Her klip ayrı bir dosyadır ve ham çıktılar saklanır. Bir klip beğenilmezse yalnızca o klip yeniden üretilip `uretim\onayli\` içinde yeni sürüm olarak değiştirilir, diğerleri etkilenmez. PixelLab ile yeniden üretmek hak harcar, kodla yapılan klipler ücretsiz değiştirilir.
