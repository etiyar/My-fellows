# Refik sağa yürüme, Gemini sprite sayfası (9 Aralık 2026)

Sohbet: Gemini, "Refik Pixel Art Sheet". Ek: `referans/refik_yurume_referans.png` (üstte Hanım'ın onaylı 8 karesi, altta Refik'in onaylı çizimi, 4x, macenta zemin).

```
Generate an image (wide landscape). The attached image: TOP ROW = 8 frames of an approved pixel-art walk cycle of a white cat (Hanim), facing right. BOTTOM LEFT = the approved pixel-art sprite of Refik (the grey tabby from your previous image). Create a walk-cycle sprite sheet of REFIK: exactly 8 frames in one single row, evenly spaced, each frame the same size, facing right. Copy the leg positions, body height and timing of each Hanim frame EXACTLY, frame by frame (frame 1 of Refik = pose of Hanim frame 1, etc.), but draw Refik with his exact colours, stripes, white areas, ringed tail and slimmer longer-legged body from the bottom-left sprite. Same scale as the bottom-left Refik sprite in every frame, all feet on the same ground line, body stays in place (no forward movement between frames). Same pixel art style: hard square pixels, 1-pixel dark outline, no anti-aliasing, no blur. Background flat pure magenta #FF00FF, no text, no numbers.
```

Sonraki adım: çıktıyı indir, `uretim\ham\` içine koy, 8 kareye böl, ızgaraya ve palete oturt, 96x96 tuvale yerleştir, GIF yap, Che'ye onaylat.

## Sonuç (9 Aralık 2026)
Hanım'ı taklit eden komut (yukarıdaki) v1 çıktısını verdi, döngüde sıçrama vardı. Onaylanan yol: Hanım'ı yok sayıp doğal kedi adımı tarif etmek. Komutun özü: yan görünüm, sağa, 8 kare tek satır; uzak arka, uzak ön, yakın arka, yakın ön bacak sırası; her karede en az 3 pati yerde; kare 5 ile 8 bacakları takas eder, kare 8 kare 1'e bağlanır; sırt düz, baş alçak, kuyruk yavaş sallanır; gövde yerinde, pati kayar; aynı ölçek, sırt yüksekliği en çok 1 piksel; magenta zemin. Ham çıktı: `ham\Refik_yurume_Gemini_sheet_v2.jpeg`.
