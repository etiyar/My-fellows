# Aşama 1: Windows İskeleti Uygulama Planı

> Archived 24 December 2026. This is a dated plan, not the current state: parts have shipped or changed since. Decisions are in `docs/kararlar.md`.

> **Ajanlar için:** Bu planı görev görev uygulamak için superpowers:subagent-driven-development (önerilen) ya da superpowers:executing-plans kullan. Adımlar `- [ ]` ile işaretlenir.

**Hedef:** İki kedi (Hanım, Refik) Windows masaüstünde, onaylı klipleriyle yürür, oturur, gerinir, esner ve yuvarlanır. Tepsi menüsü, okşama, tam ekranda gizlenme çalışır.

**Mimari:** Platformdan bağımsız `kedi-core` (paket okuma, oynatıcı, davranış, mizaç, sahne çizimi, isabet testi) ve ince bir Win32 kabuğu `kedi-win`. Çekirdek Linux'ta başsız test edilir. Kabuk Che'nin bilgisayarında derlenir.

**Teknoloji:** Rust stable (1.97), `serde`/`serde_json`, `image` (yalnızca png), `windows` crate, `tray-icon`. Paketleme aracı Python 3 + Pillow.

**Spec:** `docs/2026-12-08-kedi-masaustu-tasarim.md` (bölüm 5, 6, 8). DeskLoaf'un `runtime.json` şeması okunamadı (GitHub robots engeli). Bu yüzden şema bu planda tanımlanır ve DeskLoaf uyumu Aşama 2'de kontrol edilir.

## Global Kısıtlar
- Tuval klip başına değişir: Hanım oturma 80x80, yürüme ve gerinme 96x96 (yürüme dosyası 80x80 ise 96x96'ya kenar boşluğuyla taşınır), esneme 80x80, yuvarlanma 104x80. Refik: oturma, yürüme, gerinme, esneme 96x96, yuvarlanma 112x88.
- Zemin çizgisi klip içinde `ground_y` alanında tutulur (96x96: 94, 80x80: 78, 104x80: 78, 112x88: 86).
- Ekran ölçeği yalnızca tam sayı: 2, 3, 4. Varsayılan 3. En yakın komşu ölçekleme.
- Hanım'ın kliplerinde aynalama yok: `walk_right` ve `walk_left` ayrı dosya. Refik'in sol klipleri onaylı aynalamayla üretilmiş dosyalardır, kod aynalama yapmaz.
- Pencere: `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`, varsayılan `WS_EX_TRANSPARENT`. Çizim `UpdateLayeredWindow`, önceden çarpılmış alfa. 20 kare/sn zamanlayıcı, vsync yok.
- İlk sürüm yalnızca ana monitör. `rcWork` kullanılır. Monitör başına DPI v2.
- Ekran kilitli, kapalı veya kediler gizliyken çizim durur. Ön plandaki pencere monitörü kaplıyorsa kediler gizlenir.
- Fotoğraflar ve `ozel/` klasörü pakete ve depoya girmez.
- "Windows ile başlat" bu aşamada yalnızca tepsi onay kutusu, varsayılan KAPALI (kayıt defterine yazmak Che'nin onayıyla açılır).

## Review Focus
1. Eksik ya da bozuk klip dosyası: uygulama çökmez, o klip yok sayılır, kedi kalan klipleriyle yaşar (Görev 1 ve 5 testleri).
2. Kedi ekran kenarına gelince: dışarı taşmaz, döner (Görev 5).
3. İki kedi üst üste: son hareket eden önde çizilir (Görev 6).
4. Ölçek ya da çözünürlük değişimi: konum ve pencere yeniden hesaplanır, kediler zeminde kalır (Görev 6 ve 7).
5. Sıfır boyutlu veya ters çalışma alanı (görev çubuğu otomatik gizli, uzak masaüstü): çökmeden varsayılan değere düşer (Görev 7).

## Dosya Yapısı
```
kod/
  Cargo.toml                      # workspace
  araclar/paketle.py              # onayli sheet -> kediler/<kedi>/paketler/temel
  kedi-core/src/{lib,pack,anim,rng,temperament,behavior,scene}.rs
  kedi-core/data/mizac_eslesme.json
  kedi-core/tests/*.rs
  kedi-onizleme/src/main.rs       # başsız simülasyon, PNG kareleri üretir
  kedi-win/src/{main,window,tray,input,watch}.rs
  build.bat                       # Windows'ta derle, build.log yaz
kediler/{hanim,refik}/{kedi.json,paketler/temel/{runtime.json,sheets/*.png}}
```

---

### Görev 1: Paket modeli ve okuyucu
**Files:** Create `kod/Cargo.toml`, `kod/kedi-core/Cargo.toml`, `kod/kedi-core/src/{lib,pack}.rs`, `kod/kedi-core/tests/pack.rs`
**Interfaces:**
- Produces: `struct Clip { name:String, frame_w:u32, frame_h:u32, frame_count:u32, ground_y:u32, frame_ms:u32, looped:bool, facing:Facing, rgba:Vec<u8> }`, `enum Facing { Right, Left, None }`, `struct Pack { clips:HashMap<String,Clip> }`, `fn Pack::load(dir:&Path)->(Pack, Vec<String>)` (uyarı listesi), `fn Pack::has(&self,&str)->bool`, `fn Pack::get(&self,&str)->Option<&Clip>`.
- runtime.json şeması: `{"clips":{"<ad>":{"sheet":"sheets/x.png","frame_w":96,"frame_h":96,"frame_count":8,"ground_y":94,"frame_ms":110,"loop":true,"facing":"right"}}}`.
- [ ] Test `loads_valid_clip`: geçici dizinde 2 karelik 8x4 png ve runtime.json, `frame_count==2`, `rgba.len()==8*4*4`.
- [ ] Test `missing_sheet_is_skipped_with_warning`: sheet dosyası yok, `Pack::load` çökmez, `has("walk_right")==false`, uyarı listesi 1 öğe.
- [ ] Test `bad_dimensions_skipped`: png genişliği `frame_w*frame_count` ile uyuşmuyor, klip atlanır, uyarı verilir.
- [ ] Gerçekle: `Pack::load` png'yi `image` ile RGBA8 çözer, boyutu doğrular, geçersiz klibi atlar.
- Doğrula: `cargo test -p kedi-core pack` hepsi geçer.
- [ ] Commit.

### Görev 2: Paketleme aracı (paralel yürütülebilir)
**Files:** Create `kod/araclar/paketle.py`, `kod/araclar/test_paketle.py`
**Interfaces:** Produces `kediler/<kedi>/paketler/temel/` (runtime.json + sheets). Klip adları: `sit_breath`, `sit_blink`, `walk_right`, `walk_left`, `stretch_right`, `stretch_left`, `yawn_right`, `yawn_left`, `roll_right`, `roll_left` (Hanım ve Refik aynı adlar). `frame_ms`: yürüme 110, gerinme 130, esneme 130, yuvarlanma 150, oturma 500 (kareler `uretim/onayli/*_sheet.png` içinde zaten döngü sırasında dizili).
- [ ] Test `test_frame_count_matches_width`: her sheet için `genislik % frame_w == 0` ve `frame_count == genislik // frame_w`.
- [ ] Test `test_all_clips_present`: iki kedi için on klibin hepsi runtime.json'da.
- [ ] Gerçekle: `uretim/onayli` dosya adlarını klip adına eşleyen tablo, kare genişliği tuvalden. 80x80 yürüme dosyası varsa 96x96'ya alttan hizalayıp ortalayarak taşı.
- Doğrula: `python3 -m pytest kod/araclar -q` geçer, `kediler/` oluşur.
- [ ] Commit.

### Görev 3: Oynatıcı
**Files:** Create `kod/kedi-core/src/anim.rs`, `kod/kedi-core/tests/anim.rs`
**Interfaces:** Consumes `Clip`. Produces `struct Player`, `Player::new(frame_count:u32, frame_ms:u32, looped:bool)->Player`, `tick(&mut self, dt_ms:u32)`, `frame(&self)->u32`, `finished(&self)->bool`, `reset(&mut self)`.
- [ ] Test `advances_after_frame_ms`: `new(3,100,true)`, `tick(100)` → `frame()==1`.
- [ ] Test `loops_back`: 3 kare, `tick(300)` → `frame()==0`.
- [ ] Test `non_loop_stops_on_last`: `looped=false`, `tick(1000)` → `frame()==2`, `finished()`.
- [ ] Test `large_dt_does_not_panic`: `tick(u32::MAX/2)`.
- Doğrula: `cargo test -p kedi-core anim`. [ ] Commit.

### Görev 4: Mizaç eşleme ve rastgele sayı
**Files:** Create `kod/kedi-core/src/{rng,temperament}.rs`, `kod/kedi-core/data/mizac_eslesme.json`, `kod/kedi-core/tests/temperament.rs`
**Interfaces:** Produces `struct Rng(u64)`, `Rng::new(seed)`, `next_f32()->f32` (0..1), `range_u32(lo,hi)->u32`; `struct Temperament { energy,sleepiness,playfulness,neediness,sociability,zoomies:u8 }`, `struct Params { walk_px_s:f32, idle_ms:(u32,u32), w_walk:f32, w_stretch:f32, w_yawn:f32, w_roll:f32 }`, `fn Params::from_temperament(&Temperament)->Params`. Hazır şablonlar `Temperament::sakin_nazli()` ve `Temperament::enerjik_deli()`.
- [ ] Test `same_seed_same_sequence`.
- [ ] Test `energetic_walks_faster_and_idles_shorter`: `enerjik_deli` için `walk_px_s` büyük, `idle_ms.1` küçük (sakin_nazli'ya göre).
- [ ] Test `sleepy_prefers_yawn_and_roll`: `sakin_nazli` için `w_yawn+w_roll` > `enerjik_deli` karşılığı.
- [ ] Gerçekle: eşleme katsayıları `mizac_eslesme.json` içinde, `include_str!` ile yüklenir.
- [ ] Commit.

### Görev 5: Davranış motoru
**Files:** Create `kod/kedi-core/src/behavior.rs`, `kod/kedi-core/tests/behavior.rs`
**Interfaces:** Consumes `Pack`, `Player`, `Params`, `Rng`. Produces `struct Cat { pub x:f32, pub facing:Facing, pub clip:String, pub last_moved_ms:u64 }`, `Cat::new(name:&str, pack:Pack, params:Params, rng:Rng, x:f32)`, `update(&mut self, dt_ms:u32, min_x:f32, max_x:f32)`, `frame_index(&self)->u32`, `pet(&mut self)` (durur, `sit_blink` oynar), `clip_name(&self)->&str`. Durumlar: Sit (nefes), Walk (hedefe), Stretch, Yawn, Roll. Yön: hareket yönüne göre `_right` ya da `_left` klip.
- [ ] Test `never_leaves_bounds`: 600 sn simülasyon, `min_x<=x<=max_x` her adımda.
- [ ] Test `missing_clip_falls_back`: `roll_*` klipsiz pakette 10 dk simülasyonda `clip_name` hiç `roll_*` olmaz, panik yok.
- [ ] Test `walk_uses_facing_clip`: sağa yürürken klip `walk_right`, sola `walk_left`.
- [ ] Test `pet_stops_and_blinks`: `pet()` sonrası bir süre `clip_name()=="sit_blink"`, `x` değişmez.
- [ ] Test `finishes_one_shot_then_returns_to_sit`: `stretch_*` bittikten sonra Sit durumuna döner.
- [ ] Gerçekle: durum makinesi, ağırlıklı seçim `Params` ile, kenara 8 piksel kala dön.
- [ ] Commit.

### Görev 6: Sahne çizimi, isabet testi, önizleme aracı
**Files:** Create `kod/kedi-core/src/scene.rs`, `kod/kedi-core/tests/scene.rs`, `kod/kedi-onizleme/{Cargo.toml,src/main.rs}`
**Interfaces:** Consumes `Cat`, `Pack`. Produces `fn render(cats:&[&Cat], packs:&[&Pack], width:u32, height:u32, scale:u32, ground_px:u32)->Vec<u8>` (BGRA, önceden çarpılmış), `fn hit_test(cats:&[&Cat], packs:&[&Pack], scale:u32, ground_px:u32, px:i32, py:i32)->Option<usize>` (yalnızca alfa>0 piksel isabet sayılır).
- [ ] Test `scale_is_integer_nearest`: 1 piksel kare 3x'te 3x3 blok.
- [ ] Test `later_mover_is_in_front`: iki kedi çakışır, `last_moved_ms` büyük olanın rengi görünür.
- [ ] Test `hit_test_ignores_transparent`: şeffaf pikselde `None`, kedi pikselinde `Some(i)`.
- [ ] Test `ground_alignment`: karenin `ground_y` satırı `ground_px` satırına düşer (farklı tuvalli iki klip aynı zeminde).
- [ ] `kedi-onizleme`: 60 sn simüle edip her 100 ms'de `out/kare_XXXX.png` yazar. Doğrula: kareleri GIF'e çevirip izle, kediler yürür ve eylemleri yapar.
- [ ] Commit.

### Görev 7: Windows penceresi ve çizim döngüsü
**Files:** Create `kod/kedi-win/{Cargo.toml,src/main.rs,src/window.rs}`
**Interfaces:** Consumes `render`, `Cat::update`. Produces `fn work_area()->(i32,i32,i32,i32)` (sol, üst, sağ, alt; geçersizse 1920x1080 varsayılanına düşer), `fn create_overlay(w:i32,h:i32,x:i32,y:i32)->HWND`, `fn present(hwnd:HWND, bgra:&[u8], w:i32, h:i32)`. Pencere çalışma alanının altında, yükseklik en büyük tuval yüksekliği x ölçek + 8 piksel. `WM_DISPLAYCHANGE`, `WM_SETTINGCHANGE`, `WM_DPICHANGED` alınınca yeniden yerleşir.
- [ ] Test (çekirdekte, Linux): `work_area_fallback_on_zero_size` için saf fonksiyon `normalize_work_area(l,t,r,b)->(i32,i32,i32,i32)` ve testi.
- [ ] Gerçekle: iki kedi 20 kare/sn çizilir.
- Doğrula (Che'nin bilgisayarında): exe çalışır, iki kedi görev çubuğunun üstünde yürür, tıklamalar alttaki pencereye geçer.
- [ ] Commit.

### Görev 8: Tepsi menüsü
**Files:** Create `kod/kedi-win/src/tray.rs`
**Interfaces:** Menü: Duraklat/Devam, Gizle/Göster, Boyut (2x, 3x, 4x), Windows ile başlat (onay kutusu, varsayılan kapalı), Çıkış. `enum TrayCmd { TogglePause, ToggleHide, Scale(u32), ToggleAutostart, Quit }`, `fn poll()->Option<TrayCmd>`.
- [ ] Gerçekle ve doğrula (Che): her komut çalışır, Çıkış uygulamayı kapatır.
- [ ] Commit.

### Görev 9: Okşama ve tıklama geçirme
**Files:** Create `kod/kedi-win/src/input.rs`
**Interfaces:** Consumes `hit_test`. 50 ms'de bir imleç yoklanır. İmleç kedinin üstündeyse `WS_EX_TRANSPARENT` kaldırılır, ayrılınca geri konur. İmleç 1,2 sn kedinin üstünde kalırsa `Cat::pet()` çağrılır.
- [ ] Doğrula (Che): imleç boş yerdeyken tıklamalar geçer, kedinin üstünde kedi okşanır, imleç ayrılınca tıklama tekrar geçer.
- [ ] Commit.

### Görev 10: Tam ekran, kilit ve tasarruf
**Files:** Create `kod/kedi-win/src/watch.rs`
**Interfaces:** `fn foreground_is_fullscreen()->bool`, `fn session_locked()->bool`. Tam ekranda ve kilitliyken pencere gizlenir, çizim döngüsü durur.
- [ ] Doğrula (Che): tam ekran video açılınca kediler gizlenir, kapanınca döner. Ekran kilidinde CPU kullanımı sıfıra yakın.
- [ ] Commit.

### Görev 11: Derleme düzeni ve teslim
**Files:** Create `kod/build.bat`, `kod/OKU_BENI.md` güncelle
- [ ] `build.bat`: `cargo build --release -p kedi-win` çalıştırır, çıktıyı `build.log` dosyasına yazar, `kediler/` klasörünü exe yanına kopyalar.
- [ ] Che bir kez Rust kurar (`winget install Rustlang.Rustup` ve Visual Studio Build Tools ya da `rustup default stable-x86_64-pc-windows-gnu`). `build.log` Che'nin masaüstü klasöründe Claude tarafından okunur, hata varsa düzeltilir.
- [ ] Commit.

## Öz Denetim
- Spec kapsamı: ayarlar penceresi, mizaç kartı arayüzü, davranış modülleri dosyaları, ikili sahneler, KDE bu planın dışında (Aşama 2 ve sonrası).
- Çekirdeğin sürülmesi Linux'ta test edilir. Windows kabuğu (Görev 7 ile 10) yalnızca Che'nin bilgisayarında doğrulanır.
