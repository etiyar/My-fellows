# Deneme Yarışması, 1. Adım: Hanım'ın Ana Karakteri

Tarih: 8 Aralık 2026.
Bu adımda yalnızca **ana karakter sayfası** çizilir: Hanım önden oturuyor ve yandan, sağa dönük ayakta duruyor. Hareketler ve PixelLab 2. adımda gelir, çünkü onlar burada kazanan çizimden üretilecek.

## Neden böyle?
- Bütün klipler bu tek sayfadan türetilecek. Sayfa yanlışsa sonraki her şey yanlış olur, bu yüzden önce yalnızca bunu doğru yapıyoruz.
- İki pozu aynı görselde istiyoruz. Böylece model aynı kediyi aynı renklerle iki açıdan çizmek zorunda kalır. İki ayrı istek atarsak tutarlılık bozulur.
- Fotoğrafları kırptım ve konum bilgisini sildim. Arka plandaki eşya az olduğu için model kediye odaklanır.

## Referans fotoğraflar (bu klasörde)
Hepsini, aşağıdaki sırayla yükle. Sıra önemli, çünkü prompt fotoğrafları numarayla anıyor.

| No | Dosya | Ne için |
|---|---|---|
| 1 | `H1_yuz_yakin.jpg` | Yüz, sağlam göz, kapalı göz, kafa lekeleri |
| 2 | `H2_onden_oturus.jpg` | Önden yüz, göğüs ve kuyruk rengi |
| 3 | `H3_dortte_uc_oturus.jpg` | Önden-yandan gövde biçimi |
| 4 | `H4_sag_yan_ayakta.jpg` | Sağ yan: gövde ve baş profili |
| 5 | `H5_sol_yan_ayakta.jpg` | Gövde oranı ve kuyruk |

**Pozlar fotoğraftan alınmaz.** Fotoğraflar günlük, rastgele çekimler; bu bir sorun değil. Model fotoğraflardan yalnızca kimliği alır: renkler, lekeler, göz, oranlar. Pozu promptun metni belirler. Promptlarda bunu açıkça yazdım.

**Pozlar doğal olur (Che'nin kararı):** Kediler gerçek bir ev kedisi gibi durur. Maskot pozu, simetrik vitrin oturuşu ya da çizgi film ifadesi yok. Bu kural iki kedi ve bütün klipler için geçerli.

Bu adımda başka fotoğraf ekleme. Fazla fotoğraf modeli dağıtır.

## Gizlilik (çalışma kuralı)
- **Nano Banana 2.1:** Google AI Studio'da, faturalandırması açık (ücretli) bir API anahtarıyla kullan. Ücretsiz katmanı ve Gemini uygulamasını kullanma.
- **GPT Image 2.5:** ChatGPT'de Ayarlar > Veri kontrolleri > "Modeli herkes için geliştir" seçeneğini **kapat**. Ya da OpenAI API Playground'u kullan.

## (a) Nano Banana 2.1
**Ayarlar:** Model Nano Banana 2.1, en-boy oranı 3:2, çözünürlük 2K, düşünme "high".
Bu model şeffaf arka plan vermiyor. Bu yüzden düz bir macenta arka plan istiyoruz, ben sonra temizleyeceğim.
**Kaç tane:** Aynı promptla 4 kez üret. Hiçbirini düzeltmeye çalışma.

```
Use the 5 attached photos as references for ONE specific real cat named Hanım. They are casual home snapshots: use them ONLY for her identity (colours, markings, eyes, body proportions). Do NOT copy their poses, camera angles, lighting or backgrounds; the poses are defined below. Photo 1: face close-up (eyes and head markings). Photo 2: front view of face, chest and tail colour. Photo 3: body shape seen from the front-side. Photo 4: right side of her body and head. Photo 5: body proportions and tail only.

Create a pixel-art character reference sheet of this exact cat, two poses side by side on one image:
LEFT: Hanım sitting the way a real house cat casually sits, seen from the front: relaxed, natural, slightly asymmetric weight, front paws close but not perfectly together, tail resting on the floor beside her, head turned a little toward the viewer. Not a mascot or show pose.
RIGHT: Hanım standing naturally mid-step in a strict side view, facing RIGHT, all four legs visible, tail raised in a soft upward curve, like a real cat about to walk.

Identity rules, all mandatory:
- Fully white cat. White body, chest, belly and all four paws. No other spots on the body.
- On top of the head, between the ears, two separate dark brown-black tabby patches like two eyebrows, divided by a thin white stripe. In the front view the patch on the viewer's RIGHT is larger and reaches down toward the forehead; the patch on the viewer's LEFT is a short small stripe near the ear. The patches never reach the eyes.
- Tail: starts with a sharp edge from the white body, grey tabby at the base, getting darker to a black tip.
- She has only ONE open eye: her own RIGHT eye, green-yellow with a large dark pupil. Her own LEFT eye was removed: it is permanently closed, drawn as a short thin light grey-pink slit with white fur around it, never black, never open, never cloudy.
- Front view: the open eye is on the viewer's LEFT, the closed slit is on the viewer's RIGHT.
- Side view facing right: we see her right side, so the single visible eye is the OPEN green-yellow eye. The closed eye is hidden on the far side.
- Pink nose, pink inner ears, large upright ears, white whiskers.
- Proportions: round full body and round face; when standing her legs are fairly long and slim and her back is slightly arched.
- No collar, no accessories.

Style rules:
- True pixel art as if drawn on a 64x64 pixel canvas per pose, then enlarged with hard square pixels. Every pixel is a crisp square block of identical size, no anti-aliasing, no blur, no gradients, no soft shading, no painterly texture.
- 1-pixel dark warm-grey outline around the cat.
- Limited palette, at most 14 colours for the whole sheet. Whites use 2-3 very light warm-grey shades for shading.
- Realistic cat anatomy and natural cat body language, drawn as a high-quality desktop-pet sprite. Not chibi, no oversized head, no cartoon expressions.
- Both poses same scale, standing on the same invisible ground line.
- Background: flat solid pure magenta #FF00FF, no floor, no shadow, no text, no labels, no frame.
```

## (b) GPT Image 2.5
**Ayarlar:** Model GPT Image 2.5 **Sunburst** (2.6'da şeffaf arka plan yok). Kalite "high", boyut 1536x1024, arka plan **transparent**. ChatGPT'de bu ayarlar görünmüyorsa promptun sonundaki arka plan cümlesi yeterli.
**Kaç tane:** 4 kez üret. Düzeltme isteme.

```
Reference images: Image 1 = face close-up of the subject (eyes, head markings). Image 2 = front view of face, chest and tail colour. Image 3 = body shape from the front-side. Image 4 = right side of her body and head. Image 5 = body proportions and tail only. All five show the same real cat, Hanım. They are casual snapshots: take ONLY her identity from them (colours, markings, eyes, proportions). Do not copy their poses, camera angles, lighting or backgrounds; the poses are defined below. Change only the art style.

Make a pixel-art character reference sheet with two poses side by side:
Left: Hanım sitting the way a real house cat casually sits, front view: relaxed and natural, slightly asymmetric weight, front paws close but not perfectly together, tail resting on the floor beside her, head turned a little toward the viewer. Not a mascot or show pose.
Right: Hanım standing naturally mid-step, strict side view facing right, four legs visible, tail raised in a soft upward curve, like a real cat about to walk.

Must keep:
1. Fully white cat; no spots except the head and tail.
2. Two separate dark brown-black tabby patches on top of the head between the ears, split by a thin white line. Front view: larger patch on the viewer's right, small short patch on the viewer's left. Patches do not reach the eyes.
3. Tail: sharp border from the white body, grey tabby at the base, darkening to a black tip.
4. One open eye only: her own right eye, green-yellow, large dark pupil. Her own left eye is permanently closed: a short thin light grey-pink slit, never black, never open.
5. Front view: open eye on the viewer's left, closed slit on the viewer's right.
6. Side view facing right shows her right side, so the one visible eye is the open green-yellow eye.
7. Pink nose and inner ears, big upright ears, white whiskers. Round body, round face; standing legs fairly long and slim, back slightly arched. No collar.

Style:
- Authentic pixel art on a 64x64 grid per pose, scaled up with hard square pixels of one uniform size. No anti-aliasing, no blur, no gradients, no painterly texture, no fake half-pixels.
- 1-pixel dark warm-grey outline. At most 14 colours in total; whites shaded with 2-3 light warm-greys.
- Realistic cat anatomy and natural cat body language as a desktop-pet sprite. Not chibi, no oversized head, no cartoon expressions.
- Same scale for both poses, same ground line.
- Transparent background. No floor, no shadow, no text, no labels.
```

## Üretimden sonra
1. Çıktıları `uretim\ham\` klasörüne, adını değiştirmeden ve üstüne yazmadan kaydet.
2. Kullandığın promptu aynen `uretim\promptlar\` klasörüne koy (bu dosya zaten o iş görür).
3. 8 görselin hepsini bana gönder: (a)'dan 4, (b)'den 4. Beğenmediklerini de gönder, karşılaştırma için gerekli.
4. Ben puanlarım: kimlik, göz tarafı, kafa lekeleri, piksel ızgarası, renk sayısı. Ardından ızgaraya oturtma ve palet adımını uygularım. Kazananı gösterir, onayını alırım.
5. Onaydan sonra 2. adım gelir: oturma ve sağa yürüme klipleri, kare kare. PixelLab da bu adımda yarışır.

## Sık hatalar ve ne yapmalı
- **Kör göz yanlış tarafta ya da açık:** Bu görsel elenir, düzeltmeye çalışma. Kalanlardan biri doğru çıkar.
- **Yan pozda iki göz birden görünüyor:** Elenir.
- **Kafa lekesi tek parça ya da gözlere iniyor:** Not et, puanı düşer.
- **Pikseller bulanık veya farklı boyda:** Sorun değil, ızgara adımında düzelir. Yine de not et.
- **Arka planda zemin veya gölge var:** Sorun değil, ben temizlerim.
