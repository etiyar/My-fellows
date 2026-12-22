# Bölüm 10: Boy

Karakter hiçbir harekette büyüyüp küçülmez. Bu bölüm, bunun nasıl sağlandığını anlatır.

## Kural

1. **Standart boy**, oturan karakterin başıdır. Buna 1,00 denir.
2. **Baş her harekette aynı boydadır.** En çok yüzde 5 oynar. Ölçünün kendi hatası için 2 puan pay vardır: araç yüzde 7'yi geçen sapmayı hata sayar.
   Ölçü yüzde 2-3 yanılabilir, bu yüzden yüzde 10'dan küçük bir sapma bazen gözden kaçar. Önce ve sonraya hep bakılır.
3. **Gövdenin kapladığı yer değişebilir.** Pusuda alçalır, kanat açınca genişler. Bu büyüme değil, duruştur.
4. **Çizim pikseli hep aynı büyüklüktedir.** Boy, uygulama çalışırken değil, paketlenirken düzeltilir.
5. **Hız boyla birlikte değişir.** Adım büyürse yürüyüş, koşu ve sinsi yürüyüş hızı da aynı oranda büyür. Yoksa ayak kayar.

## Boy kartı

`uretim/onayli/<ad>.pet.json` içinde durur. Başın hangi karede, hangi kutuda olduğunu söyler:

    "boy": {"olculer": {
      "oturan": ["turn_right", 3, [46, 1, 76, 33]],
      "ayakta": ["walk_right", 0, [54, 24, 89, 54]],
      "pusu":   ["stalk_right", 0, [100, 45, 132, 75]]}}

İlk ölçü standarttır. Ötekiler, baş başka açıdan çizildiği için eklenir. Bir ölçüyü ancak o kare gözle onaylandıktan
sonra ekle: kart, onayladığın boyu "doğru" sayar.

## Adımlar

1. Boy kartını yaz.
2. `python kod/araclar/boy.py olc <ad>` çalıştır. Sapan klipleri ve önerilen oranı yazar.
3. Oranı `duzeltme` bölümüne yaz: `"stalk": {"boy": 1.33}`. Köprü klipte kare başına ver: `"stand": {"boy": [1, 1, 1.1, 1.1]}`.
4. `python kod/araclar/paketle.py <ad>` ile paketle, yeniden ölç, önce ve sonrasını yan yana gör.
5. Oran 1,5'i aşıyorsa ya da çizgi bozuluyorsa boylama; yeniden çizdir.

## Denetim

| Ne | Nerede | Ne zaman |
|---|---|---|
| Sapan klip var mı | `mufredat.py denetle` | Her değişiklikte (CI) |
| Ölçünün kendisi doğru mu | `test_boy.py`, boyu bilinen karelerle | Her değişiklikte (CI) |
| Oynanan geçişte boy sıçrıyor mu | `mufredat.py gecis` | Sürüm öncesi denetim düğmesi |

## Aracın göremediği

Baş çok dönük, eğik ya da gözü kapalıysa araç sayı vermez, klibi "gözle bak" diye yazar: önden oturuş, yukarı
bakış, mama, su, tırmalama ve uyku. Bunlara insan bakar. Onaylanan klip görüntüsüne kilitlenir (borç dosyasında
`boy-gozle`): bir pikseli bile değişirse CI kırılır ve yeniden bakılır.

## Dersler

- **Aynı pozu karşılaştırmak yetmez.** Eski denetim yalnız aynı pozdaki kareleri ölçüyordu. Uçuş ile yürüyüş ayrı poz
  olduğu için ejderhanın uçarken yüzde 30 kadar büyümesini kaçırdı. Ortak ölçü her pozda bulunan bir parça olmalı: baş.
- **Ölçüyü önce bilinen bir şeyle sına.** Boyunu bilerek değiştirdiğin karede doğru sayıyı vermeyen ölçüye güvenme.
- **Klibi tek başına ölçmek yetmez.** Refik'in koşusu tek başına kurala uyuyordu ama kalkıştan koşuya geçerken yüzde 9
  sıçrıyordu. Bunu oynanan geçişleri ölçen sanal test buldu.
- **Düzeltme bir kusuru gizleyebilir.** Boylanan klibin karesi büyüyünce kesik kuyruk kenardan uzaklaştı ve denetçi
  "düzeldi" dedi. Kapanan her bulgu için "gerçekten mi düzeldi" diye sor. Kesikler artık pakette taşınıyor.
- **Büyütmek küçük kusuru da büyütür.** Sinsi yürüyüşteki 5 piksellik titreme 7 piksel oldu. Boyladıktan sonra
  bütün denetimi yeniden çalıştır.
- **Gemini her sayfada karakteri başka boyda çizer.** Boyu çizdirirken tutturmaya uğraşma: kesimden sonra ölç, düzelt.
- **"Ölçemedim" sessiz kalmasın.** İlk sürüm ölçemediği 46 klibi yalnız ekrana yazıyordu; biri bozulsa test yeşil
  kalırdı. Ölçülemeyen her şey, onaylı haline kilitlenmeli.
- **Türetilen sayıyı yeniden ölçme, hesapla.** Büyütülen yürüyüşün hızı yeniden ölçülünce azaldı (47'den 45'e, doğrusu
  52). Ayak kayardı. Hız artık eski ölçüm çarpı boy oranıdır.
- **Açık sorun nota değil, teste yazılır.** Boy sorunu ejderha notlarında iki hafta "açık" diye durdu. Test olsaydı
  aynı gün kapanırdı.
- **Yavaş test de kusurdur.** Boy ölçümü ilk halinde Python testlerini 180 saniyeye çıkardı. Değişmeyen klip artık
  yeniden ölçülmez, testler paralel koşar. Yeni bir denetim eklerken süresini de yaz.
- **Kendi işini başkasına çürüttür.** Testlerin hepsi yeşilken bağımsız denetçi dört gerçek hata buldu.
