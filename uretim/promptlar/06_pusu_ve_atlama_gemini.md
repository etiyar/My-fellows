# Pusu ve atlama klipleri, Gemini komutları (9 Aralık 2026)

Amaç: fare oyunlarının devamı. İmleç yerde ve uzaktaysa kedi sinsice yaklaşır (`stalk`), sonra atlar (`pounce`), sonra mevcut `run` klibiyle kaçar ("yakala ve kaç").

Ek (her komutta): `referans/refik_pati_vurma_referans.png` (solda yandan oturuş sağa bakan, sağda önden oturuş, 4x, macenta zemin). Hanım için `referans/hanim_pati_vurma_referans.png`.

Motor tarafı kararları (klip yapısına etki eder):
- `stalk_{sag,sol}`: döngülü, 8 kare, yavaş (yaklaşık 35 px/s, ölçülecek). Öncesinde `stand` köprüsü, sonrasında `pounce`.
- `pounce_{sag,sol}`: tek seferlik, 8 kare. Havada kare var: tuval yüksekliği tüm karelerde aynı, zemin çizgisi sabit, kedi havadayken zeminin üstünde çizilir. Yatay ilerlemeyi motor ekler (klip süresince yaklaşık 50 oyun pikseli), klibin kendisi yerinde çizilir.
- Tuval: stalk 96x96 (Refik), pounce 128x112 (havada ve uzanırken genişlik ve yükseklik gerekir). Hanım'ın tuvali swat ve koşuya göre ayarlanır.

## 1. Refik, sinsi yaklaşma (stalk), sağa

```
Generate an image (wide landscape). The attached image shows the approved pixel-art cat Refik (grey brown mackerel tabby, white chest and paws, ringed dark tail): left = sitting, side view facing right; right = sitting, front view. Create a sprite sheet of Refik STALKING, side view facing right: exactly 8 frames in one single row, evenly spaced, each frame the same size, same scale as the attached sitting sprite. It is a slow creeping hunting walk: body pressed low to the ground, belly close to the floor, shoulder blades raised, head low and stretched forward, eyes fixed ahead, ears pointing forward, tail low and straight behind him with the tip slowly twitching. Legs are bent, paws placed one at a time in the order far back paw, far front paw, near back paw, near front paw, then repeating; at least 3 paws touch the ground in every frame. The body stays in place (no forward movement between frames), only the paws move. Frame 8 flows seamlessly back into frame 1. All paws on the same ground line, body height changes by at most 1 pixel between frames. Pixel art: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur. Background flat pure magenta #FF00FF, no text, no numbers.
```

## 2. Refik, atlama (pounce), sağa

```
Generate an image (wide landscape). The attached image shows the approved pixel-art cat Refik (grey brown mackerel tabby, white chest and paws, ringed dark tail): left = sitting, side view facing right; right = sitting, front view. Create a sprite sheet of Refik POUNCING on prey, side view facing right: exactly 8 frames in one single row, evenly spaced, each frame the same size and the same scale as the attached sprite, and every frame has the same height with the same ground line at the bottom. Frames: 1 crouched low, rear end wiggling up. 2 rear end wiggles the other way, front paws low. 3 rear legs coiled under the body, ready to jump. 4 push off: body stretched forward, rear legs extended, front paws reaching ahead. 5 airborne peak: the whole cat is in the air ABOVE the ground line, body stretched horizontally, front paws extended forward, rear legs trailing, ears flat. 6 descending, front paws about to touch the ground. 7 landing: front paws pressed down together on the ground in front of him, rear end still raised. 8 settling: body lowering, front paws still pinned down. The cat stays in place horizontally (no forward movement between frames, the jump is only drawn up and down and stretched). Pixel art: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur. Background flat pure magenta #FF00FF, no text, no numbers.
```

## 3 ve 4. Hanım

Aynı iki komut, "Refik" yerine "Hanım" (white cat with a dark patch on the head and a dark ringed tail, blind left eye, small pink nose), ek olarak Hanım'ın referansı. Hanım sağa bakarken sol gözü görünmez (kör göz kameradan uzakta).

## Sonuç
(Çıktılar geldikçe buraya yazılır.)
