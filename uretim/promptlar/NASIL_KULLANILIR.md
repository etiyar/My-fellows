# Gemini ile sayfa üretme: nasıl kullanılır

1. `uretim/promptlar/<karakter>/toplu_<paket>.md` (veya `acilar.md`) dosyasını aç, içindeki ilk satır hangi görselleri hangi sırayla ekleyeceğini söyler.
2. Gemini'ye bu görselleri o sırayla ekle, ardından md dosyasını da ekle.
3. Mesaj olarak yalnızca şunu yaz: `Follow the attached prompt file exactly and generate the image.`
4. Çıkan görseli indir, Claude'a yükle. Claude dosya adını ve yerini kendisi ayarlar.

Izgaralar karakterden bağımsızdır ve `uretim/promptlar/_izgaralar/` içinde durur. Aynı kare düzenine sahip sayfalar aynı ızgarayı kullanır (ad: satırlardaki kare sayıları, örnek `izgara_8-6-6.png`).

## Mankenli sayfalar (`tasima/`)
Sıra: `<karakter>_poz.png`, `_izgaralar/manken_tasima.png`, `<karakter>_tasima.md`. Mesaj aynıdır. Referanslar `kod/araclar/manken_tasima.py` ile üretilir; manken ve poz sayfası aynı ölçektedir.
