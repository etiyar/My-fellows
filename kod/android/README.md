# Kedi Duvar Kağıdı (Android)

Kedi Masaüstü'nün Android canlı duvar kağıdı kabuğu. Rust motoru
(`kod/kedi-android`) şeridi çizer, bu klasördeki Kotlin kodu onu ana ekrana basar.

## Derleme

Yalnızca CI'da derlenir (`.github/workflows/android.yml`): Rust testleri, cargo-ndk ile
`libkedi_android.so` (arm64-v8a), sonra `gradle assembleRelease`. APK, Actions sayfasında
`KediDuvarKagidi-apk` adlı artifact olarak 30 gün saklanır. Yerelde derleme beklenmez.

Gradle sarmalayıcısı (wrapper) yok, CI'daki sistem `gradle` komutu kullanılır.

<!-- Sürüm uyumu: AGP 8.7.3 için Gradle 8.9 ya da üzeri gerekir, Kotlin 2.0.21 bu AGP ile
uyumludur, compileSdk 35 AGP 8.7.x ile desteklenir, JDK 17 gerekir. ubuntu-latest üzerindeki
Gradle bu aralığın altına düşerse build.gradle.kts içindeki sürümler birlikte düşürülmeli. -->

## Yükleme

1. GitHub Actions çalışmasından `KediDuvarKagidi-apk` artifact'ini indirip zipten çıkar.
2. APK'yı telefona aktar, "bilinmeyen kaynaklardan yükle" iznini ver ve yükle.
3. "Kedi Duvar Kağıdı" uygulamasını aç, "Duvar kağıdı olarak ayarla" düğmesine bas.

## İmza anahtarı

`kedi-imza.jks` (takma ad `kedi`, parola `kedikedi`) herkese açık bir hobi anahtarıdır.
Güvenlik sağlamaz, tek amacı her sürümün aynı anahtarla imzalanması ve güncellemenin
mevcut kurulumun üstüne yüklenebilmesidir. Hem debug hem release bu anahtarı kullanır.

## Ayarlar

- Arka plan rengi: 6 hazır renk.
- Arka plan görseli: galeriden seç (ekrana göre ortadan kırpılır) ya da kaldır.
- Kedi boyutu: otomatik ya da 2x ile 6x arası.
- Alt boşluk: kedilerin dock'un üstünde yürümesi için, 0 ile 200 dp arası (varsayılan 72).
- Objeler: yatak, mama ve su kabı açık ya da kapalı.

Kediler boş bir yere dokununca tepki verir (launcher dokunma olayını duvar kağıdına
iletiyorsa).
