# Şarj şoku ve Android arayüzü planı (17 Aralık 2026)

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

Durum: plan. Kod ve çizimler onaydan sonra eklenir, hepsi tek Android sürümünde (0.3.0) çıkar.

## 1. Şarj şoku

Şu an: 2,5 saniye kıvılcım noktaları, ardından 6 saniye koşuşturma, 60 saniye bekleme. İlk aşama (parlama) en az 0,6 saniye.

Hedef, üç aşama:

1. **Şok (0,6 saniye):** kediler `shock_<yön>` klibini oynar (tüyler diken, kuyruk şişmiş, küçük sıçrama). Kod ek olarak sprite'ı beyaz mavi parlatır ve sağa sola titretir.
2. **Kıvılcım (yaklaşık 1,9 saniye):** kısa çatallı yıldırım çizgileri ve kıvılcımlar kedinin çevresinde söner. Kedinin üstünde ⚡ balonu çıkar (balon modülü hazır).
3. **Koşuşturma (6 saniye):** zaten çalışıyor.

Çizim: `uretim/promptlar/yalama_ve_selam/19` ile `22` (Refik ve Hanım, sağ ve sol, 8 kare). Şimşek ve kıvılcım çizilmez, kod çizer. Klip yoksa motor yalnız kod efektini oynar.

Kod işleri: `shock_*` klibi için çekirdekte tek seferlik eylem, parlama ve titreme için render katmanında kedi başına renk ve ofset, yıldırım çizgisi çizici, balon tetiği, testler.

## 2. Gece kararması

Ayarlarda anahtar var. Varsayılan kapalı olacak.

## 3. Android arayüzü

Sorunlar: sistem temasında alt alta dizilmiş anahtarlar, önizleme yok, gruplama yok, kedilere dair görsel yok.

Karar: Compose yerine mevcut View sistemi. Gerekçe: yeni bağımlılık yok, CI'da kırılma riski düşük, APK küçük. Bedeli: daha çok elle çizim kodu.

Parçalar:

1. **Tema:** krem ve sıcak tonlar, yuvarlak köşeli kartlar, tek tip boşluk ölçüsü, karanlık modda sistemi izler, dokunma alanı en az 48 dp.
2. **Üstte canlı önizleme:** gerçek motor, seçili ayarlarla küçük bir şeritte çalışır (boyut, gölge, objeler, davranışlar anında görünür). Motoru ikinci bir örnek olarak ImageView'a çizeriz, duvar kağıdı servisinden bağımsız.
3. **Kartlar:**
   - Görünüm: arka plan rengi ve görseli, boyut, alt boşluk, gölge.
   - Objeler: yedi anahtar yerine ikonlu seçim çipleri (ikon: objenin kendi sprite'ı).
   - Davranışlar: her anahtarın altında tek satır açıklama.
4. **Sabit alt buton:** "Duvar kağıdı yap".
5. **Ayrıntılar:** bölüm başlıklarında pikselli kedi ikonu, metinlerin Türkçe gözden geçirilmesi, boş durum ve hata iletileri.

Doğrulama: arayüzü sandbox'ta göremem. CI derlemeyi doğrular, görünüm için APK telefonda denenir ve ekran görüntüleriyle bir düzeltme turu yapılır.

## Sıra

1. Gemini'den 19 ile 22 (kullanıcı).
2. Kod: şok katmanları, gece kararması varsayılanı, ardından arayüz.
3. Sayfalar gelince `shock_*` klipleri paketlere eklenir, test, tek PR, onay, yayın.
