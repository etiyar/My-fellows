# Deneme Yarışması, 2. Adım: Hanım'ın İlk Klipleri

Tarih: 8 Aralık 2026. Kaynak: `uretim\onayli\` içindeki onaylı ana karakter (v2).

## A. Oturma kliplerini yapay zekâ kullanmadan yaptım
Oturmada kedi yerinden kıpırdamıyor, yalnızca nefes alıyor ve göz kırpıyor. Bunu kodla, ana karakterin üzerinde yaptım:
- `hanim_oturma_nefes`: 2 kare. Göğüs ve baş 1 piksel yükselir.
- `hanim_oturma_goz_kirpma`: 3 kare (yarı kapalı, kapalı, yarı kapalı). Yalnızca sağlam göz kırpar. Kör göz her karede aynı kalır.

Böylece kimlik %100 korunuyor, renk kayması olmuyor ve maliyeti sıfır. Yapay zekâ yalnızca pozun değiştiği kliplerde kullanılacak.

## B. Sağa yürüme: iki aracın yarışması
Gerçek bir yürüme videosu gerekmiyor (Che'nin kararı). Model, normal bir kedi yürüyüşünü ana karakterin üzerine uygular. Kedinin yürüyüş sırasını promptta tek tek tarif ettim.

Hedef: 8 karelik döngü, 80x80 tuval, sağa dönük, yandan.

### B1. PixelLab
**Neden:** Hazır bir pixel art karakteri hareket ettirmek için yapılmış. Pikseli ve paleti koruma olasılığı yüksek.
**Gizlilik:** PixelLab girdileri eğitimde kullanmadığını söylüyor.

1. pixellab.ai'de oturum aç ve web editörünü aç. Aseprite eklentisi de aynı işi görür.
2. **Animate with text (New)** aracını seç. Bu araç ücretsiz katmanda da var, 4 ile 16 arası kare üretiyor.
3. Referans olarak `Hanim_ana_yurume_sag_80_v2.png` dosyasını yükle (şeffaf, 80x80). Büyütülmüş macenta sürümünü **yükleme**.
4. Ayarlar: tuval 80x80, kare sayısı 8, görünüm "side" (yandan). Yön seçeneği varsa "east" ya da "right" seç. Renk seçeneklerinde referansın renklerini zorunlu tut ("force colors" ya da "use reference palette"). Arka plan şeffaf olsun.
5. Aksiyon metni:

```
calm natural cat walk cycle to the right, side view, 8 frames, relaxed real house cat gait, head level, back straight, tail held up with a gentle curve and a small sway at the tip, body height steady, paws planted firmly with no sliding, keep the exact same cat, colours and pixel size as the reference, the single visible eye stays open
```

6. 4 kez üret. Her sonucu PNG sprite sheet ya da kare kare dışa aktar. GIF de varsa onu da gönder.

> Not: PixelLab arayüzündeki adlar zamanla değişebiliyor. Aynı adı bulamazsan ekranın görüntüsünü gönder, birlikte bulalım.

### B2. Nano Banana 2.1
**Ayarlar:** Nano Banana 2.1, düşünme "high", çözünürlük 2K. En-boy oranı 2:1, yoksa 16:9.
**Yükle:** Yalnızca `ref_hanim_yurume_sag_x8_macenta.png`. Bu dosya ana karakterin 8 kat büyütülmüş hâli. Fotoğraf **yükleme**: ana karakter artık kimliğin kaynağı.
**Kaç tane:** 4 kez üret.

```
The attached image is the approved pixel-art sprite of a white cat named Hanım, facing right, on an 80x80 pixel grid enlarged 8x. Keep her EXACTLY: same pixel size, same outline, same colours, same proportions, same head markings, same tail. Do not redesign her.

Draw an 8-frame walk cycle of this exact sprite, walking to the RIGHT, strict side view, laid out as a grid of 4 columns x 2 rows, read left to right then top to bottom. Every frame is the same size, the cat is the same scale in every frame, and every frame shares the same ground line.

Natural, calm real house-cat walk (not a cartoon walk). We see her right side, so the near legs are her RIGHT legs; draw the far LEFT legs slightly darker so the two sides never get confused.
Frame 1: near front leg reaching forward and touching down; far hind leg forward under the belly; near hind leg pushing back; far front leg back.
Frame 2: weight on the near front leg, body 1 pixel lower.
Frame 3: near hind leg swings forward under the body; far front leg lifts.
Frame 4: far front leg reaches forward; body back to normal height.
Frame 5: far front leg touches down ahead; near hind leg forward under the belly; far hind leg pushing back; near front leg back.
Frame 6: weight on the far front leg, body 1 pixel lower.
Frame 7: far hind leg swings forward; near front leg lifts.
Frame 8: near front leg reaches forward, ready to loop to frame 1.

Mandatory in every frame:
- Head level and steady, back straight, tail held up in a gentle curve, only the tail tip sways by 1-2 pixels.
- Only ONE eye is visible: her right eye, open, green-yellow. Never draw the closed eye in this side view. No blinking.
- Feet that are on the ground do not slide.
- Same palette as the reference, no new colours, no anti-aliasing, no blur, hard square pixels of identical size.
- Background: flat solid pure magenta #FF00FF everywhere, no grid lines, no frame borders, no numbers, no text, no shadow.
```

## Sonra
1. Çıktıları `uretim\ham\` klasörüne kaydet. PixelLab'ın 4 sonucunu ve Nano Banana'nın 4 sonucunu bana gönder.
2. Ben her birini kare kare ayırırım, ızgaraya ve palete oturturum, döngü GIF'ine çeviririm.
3. Kalite listesiyle puanlarım: kimlik, göz, ızgara, palet, ayak kayması, döngü geçişi.
4. Kazanan yöntem sola yürüme ve diğer hareketli klipler için standart olur.
