
# Kedi Masaüstü: Aşama 1 (Windows) derleme ve çalıştırma

## Bir kez yapılacak: Rust kurulumu
1. PowerShell aç, çalıştır: `winget install Rustlang.Rustup`
2. Visual Studio Build Tools yoksa: `winget install Microsoft.VisualStudio.2022.BuildTools`
   ("C++ ile masaüstü geliştirme" bileşenini seç.)
3. Yeni bir PowerShell aç: `rustc --version` sürüm yazmalı.

## Derleme
`kod\build.bat` dosyasına çift tıkla. Sonuç `kod\dagitim\KediMasaustu.exe` ve yanındaki `kediler` klasörü.
Hata olursa `kod\build.log` dosyasını Claude'a okut (masaüstündeki proje klasörü).

## Çalıştırma
`KediMasaustu.exe` çalıştır. Kediler görev çubuğunun üstünde gezer, sistem tepsisinde simge çıkar.
- Tepsi menüsü: Duraklat/Devam, Gizle/Göster, Boyut (2x/3x/4x), Windows ile başlat, Çıkış.
- İmleç kedinin üstünde 1,2 sn kalırsa kedi okşanır.
- Tam ekran uygulamada ve ekran kilidinde kediler gizlenir.
- Sorun olursa exe yanındaki `kedi.log` dosyasına bakılır.

## Bilinen sınırlar (Aşama 1)
- Boyut ve "Windows ile başlat" dışında ayar kaydedilmez, boyut her açılışta 3x.
- Yalnızca birincil monitör.
- Windows kodu Linux'ta derlenemedi, yalnızca Che'nin bilgisayarında doğrulanır.
