# Gemini ile sayfa üretme: nasıl kullanılır

1. `uretim/promptlar/<karakter>/toplu_<paket>.md` (veya `acilar.md`) dosyasını aç, içindeki ilk satır hangi görselleri hangi sırayla ekleyeceğini söyler.
2. Gemini'ye bu görselleri o sırayla ekle, ardından md dosyasını da ekle.
3. Mesaj olarak yalnızca şunu yaz: `Follow the attached prompt file exactly and generate the image.`
4. Çıkan görseli indir, Claude'a yükle. Claude dosya adını ve yerini kendisi ayarlar.

Izgaralar karakterden bağımsızdır ve `uretim/promptlar/_izgaralar/` içinde durur. Aynı kare düzenine sahip sayfalar aynı ızgarayı kullanır (ad: satırlardaki kare sayıları, örnek `izgara_8-6-6.png`).

## Taşıma sayfaları (`tasima/`)
Sıra: `<karakter>_dogal.png`, `_izgaralar/izgara_3-3_dik.png`, `<karakter>_tasima.md`. Mesaj aynıdır. Görseller `kod/araclar/manken_tasima.py` ile üretilir.

Ders (23 Aralık 2026): Gemini gri mankeni şekliyle birlikte kopyalar. Manken basit çizilince kedi de boru gövdeli ve eklemsiz çıktı. Manken yalnız yer ve sıra için kullanılır; anatomi, karakterin onaylı doğal karelerinden ve yazıdan verilir.
