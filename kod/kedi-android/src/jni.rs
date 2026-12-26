//! JNI köprüsü: Kotlin `com.etiyar.kedimasaustu.Native` nesnesinin `external` işlevleri.
//! Tutamaç, `Box<Engine>` işaretçisinin sayı hâlidir; 0 hata demektir. Hiçbir işlev panik ya da hata fırlatmaz,
//! hatalar `lastError` ile okunur.
use crate::Engine;
use jni::objects::{JByteBuffer, JObject, JString};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Mutex;

static SON_HATA: Mutex<String> = Mutex::new(String::new());

fn hata_yaz(s: String) {
    *SON_HATA.lock().unwrap_or_else(|e| e.into_inner()) = s;
}

fn motor<'a>(h: jlong) -> Option<&'a mut Engine> {
    if h == 0 {
        None
    } else {
        // Güvenli: tutamaç `create` ile üretilir, `destroy` çağrılana kadar geçerlidir. Kabuk tek iş parçacığından kullanır.
        Some(unsafe { &mut *(h as *mut Engine) })
    }
}

fn panik_metni(e: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        format!("panik: {s}")
    } else if let Some(s) = e.downcast_ref::<String>() {
        format!("panik: {s}")
    } else {
        "panik".to_string()
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_create(
    mut env: JNIEnv,
    _this: JObject,
    files_dir: JString,
    screen_w: jint,
    screen_h: jint,
    scale: jint,
    bottom_margin_px: jint,
    objects: JString,
    shadow_pct: jint,
) -> jlong {
    let dir: String = match env.get_string(&files_dir) {
        Ok(s) => s.into(),
        Err(e) => {
            hata_yaz(format!("klasör adı okunamadı: {e}"));
            return 0;
        }
    };
    let objs: String = env.get_string(&objects).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| {
        Engine::new(&PathBuf::from(dir), screen_w, screen_h, scale.max(1) as u32, bottom_margin_px, &objs, shadow_pct.clamp(0, 100) as u8)
    }));
    match r {
        Ok(Ok(e)) => Box::into_raw(Box::new(e)) as jlong,
        Ok(Err(m)) => {
            hata_yaz(m);
            0
        }
        Err(p) => {
            hata_yaz(panik_metni(p));
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_stripHeight(_env: JNIEnv, _this: JObject, h: jlong) -> jint {
    motor(h).map(|e| e.strip_size().1).unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_step(_env: JNIEnv, _this: JObject, h: jlong, dt_ms: jint) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.step(dt_ms.max(0) as u32))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_render(
    env: JNIEnv,
    _this: JObject,
    h: jlong,
    out: JByteBuffer,
) -> jboolean {
    let Some(e) = motor(h) else { return JNI_FALSE };
    let (Ok(ptr), Ok(cap)) = (env.get_direct_buffer_address(&out), env.get_direct_buffer_capacity(&out)) else {
        hata_yaz("ByteBuffer doğrudan (direct) değil".into());
        return JNI_FALSE;
    };
    if ptr.is_null() {
        return JNI_FALSE;
    }
    // Güvenli: Kotlin tamponu `allocateDirect` ile ayırır ve çağrı sürerken başka yerde kullanmaz.
    let buf = unsafe { std::slice::from_raw_parts_mut(ptr, cap) };
    match catch_unwind(AssertUnwindSafe(|| e.render(buf))) {
        Ok(true) => JNI_TRUE,
        Ok(false) => JNI_FALSE,
        Err(p) => {
            hata_yaz(panik_metni(p));
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_touch(_env: JNIEnv, _this: JObject, h: jlong, x: jfloat, y: jfloat) -> jboolean {
    let Some(e) = motor(h) else { return JNI_FALSE };
    match catch_unwind(AssertUnwindSafe(|| e.touch(x, y))) {
        Ok(true) => JNI_TRUE,
        Ok(false) => JNI_FALSE,
        Err(p) => {
            hata_yaz(panik_metni(p));
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setEnvironment(
    _env: JNIEnv,
    _this: JObject,
    h: jlong,
    hour: jint,
    battery: jint,
    charging: jboolean,
) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_environment(hour, battery, charging != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_lastError(env: JNIEnv, _this: JObject) -> jstring {
    let s = SON_HATA.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match env.new_string(s) {
        Ok(j) => j.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_destroy(_env: JNIEnv, _this: JObject, h: jlong) {
    if h != 0 {
        drop(unsafe { Box::from_raw(h as *mut Engine) });
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setFeatures(
    _env: JNIEnv,
    _this: JObject,
    h: jlong,
    pair: jboolean,
    care: jboolean,
    clock: jboolean,
    shock: jboolean,
    dim: jboolean,
    gestures: jboolean,
    scenes: jboolean,
    effects: jboolean,
    moods: jboolean,
    ambient: jboolean,
) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_features(pair != 0, care != 0, clock != 0, shock != 0, dim != 0, gestures != 0, scenes != 0, effects != 0, moods != 0, ambient != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setFestive(_env: JNIEnv, _this: JObject, h: jlong, on: jboolean, hello: jboolean) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_festive(on != 0, hello != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_celebrate(_env: JNIEnv, _this: JObject, h: jlong) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.celebrate())) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setDate(_env: JNIEnv, _this: JObject, h: jlong, year: jint, month: jint, day: jint, minute: jint) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_date(year, month, day, minute))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_arrive(_env: JNIEnv, _this: JObject, h: jlong) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.arrive())) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_shake(_env: JNIEnv, _this: JObject, h: jlong) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.shake())) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_scrolled(_env: JNIEnv, _this: JObject, h: jlong) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.scrolled())) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_welcome(_env: JNIEnv, _this: JObject, h: jlong) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.welcome())) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setManualRefill(_env: JNIEnv, _this: JObject, h: jlong, on: jboolean) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_manual_refill(on != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setButterflies(_env: JNIEnv, _this: JObject, h: jlong, n: jint) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_butterflies(n.clamp(1, 5) as u8))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setDemo(_env: JNIEnv, _this: JObject, h: jlong, on: jboolean) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_demo(on != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setEffects(_env: JNIEnv, _this: JObject, h: jlong, ring: jboolean, firework: jboolean, flower: jboolean) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_effects(ring != 0, firework != 0, flower != 0))) {
            hata_yaz(panik_metni(p));
        }
    }
}

/// Sıradaki efekt (tür, yer) ya da -1.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_takeEffect(_env: JNIEnv, _this: JObject, h: jlong) -> jlong {
    motor(h).and_then(|e| catch_unwind(AssertUnwindSafe(|| e.take_effect())).ok()).unwrap_or(-1)
}

/// Efekt bilgisi: [kare genişliği, yüksekliği, kare sayısı, kare süresi ms, çapa x, çapa y]; bilinmiyorsa boş.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_effectInfo(env: JNIEnv, _this: JObject, kind: jint) -> jni::sys::jintArray {
    let Some(d) = kedi_core::sprite_efekt::def(kind.clamp(0, 255) as u8) else { return std::ptr::null_mut() };
    let v = [d.frame_w as jint, d.frame_h as jint, d.frames as jint, d.frame_ms as jint, d.anchor.0 as jint, d.anchor.1 as jint];
    let Ok(arr) = env.new_int_array(6) else { return std::ptr::null_mut() };
    if env.set_int_array_region(&arr, 0, &v).is_err() {
        return std::ptr::null_mut();
    }
    arr.into_raw()
}

/// Efekt karesi (ARGB piksel dizisi), `scale` kat büyük.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_effectImage(env: JNIEnv, _this: JObject, kind: jint, idx: jint, scale: jint) -> jni::sys::jintArray {
    let Some((rgba, _, _)) = kedi_core::sprite_efekt::frame(kind.clamp(0, 255) as u8, idx.max(0) as u32, scale.clamp(1, 8) as u32) else { return std::ptr::null_mut() };
    let px: Vec<jint> = rgba.chunks_exact(4).map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]) as jint).collect();
    let Ok(arr) = env.new_int_array(px.len() as i32) else { return std::ptr::null_mut() };
    if env.set_int_array_region(&arr, 0, &px).is_err() {
        return std::ptr::null_mut();
    }
    arr.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_status(env: JNIEnv, _this: JObject, h: jlong) -> jstring {
    let s = motor(h).and_then(|e| catch_unwind(AssertUnwindSafe(|| e.durum())).ok()).unwrap_or_default();
    match env.new_string(s) {
        Ok(j) => j.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_dragTo(_env: JNIEnv, _this: JObject, h: jlong, x: jfloat) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.drag_to(x))) {
            hata_yaz(panik_metni(p));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_grab(_env: JNIEnv, _this: JObject, h: jlong, x: jfloat, y: jfloat) -> jboolean {
    let grabbed = motor(h).map(|e| catch_unwind(AssertUnwindSafe(|| e.grab(x, y))).unwrap_or(false));
    if grabbed == Some(true) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_dropObject(env: JNIEnv, _this: JObject, h: jlong) -> jstring {
    let s = motor(h).and_then(|e| catch_unwind(AssertUnwindSafe(|| e.drop_object())).ok()).unwrap_or_default();
    metin(env, &s)
}

/// "ok:<key>", then perhaps a remark on a line of its own, or what went wrong.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_importCharacter(mut env: JNIEnv, _this: JObject, files_dir: JString, file: JString) -> jstring {
    let dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let file: String = env.get_string(&file).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| crate::install_character(&PathBuf::from(dir), &PathBuf::from(file))));
    let s = match r {
        Ok(Ok((k, remark))) => format!("ok:{k}{}", remark.map(|r| format!("\n{r}")).unwrap_or_default()),
        Ok(Err(m)) => m,
        Err(p) => panik_metni(p),
    };
    metin(env, &s)
}

/// Arayüz dilini seçer (`false`: Türkçe).
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_setEnglish(_env: JNIEnv, _this: JObject, on: jboolean) {
    kedi_core::dil::set_english(on == JNI_TRUE);
}

/// Yazının seçili dildeki hali (ortak sözlük).
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_translate(mut env: JNIEnv, _this: JObject, s: JString) -> jstring {
    let s: String = env.get_string(&s).map(|s| s.into()).unwrap_or_default();
    metin(env, kedi_core::dil::t(&s))
}

/// "new:<version>\n<url>\n<sha256>", "none", or "error:<message>".
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_checkUpdate(mut env: JNIEnv, _this: JObject, json: JString, current: JString) -> jstring {
    let json: String = env.get_string(&json).map(|s| s.into()).unwrap_or_default();
    let current: String = env.get_string(&current).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| kedi_core::guncelleme::android_update(&json, &current)));
    let s = match r {
        Ok(Ok(Some(u))) => format!("new:{}\n{}\n{}", u.version, u.url, u.sha256),
        Ok(Ok(None)) => "none".to_string(),
        Ok(Err(m)) => format!("error:{m}"),
        Err(p) => format!("error:{}", panik_metni(p)),
    };
    metin(env, &s)
}

/// The characters that can be downloaded (JSON, see `CATALOGUE`).
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_catalogue(env: JNIEnv, _this: JObject) -> jstring {
    metin(env, crate::CATALOGUE)
}

/// Where the file of a character for this version of the app is: "ok:<url>\n<sha256>" or "error:<text>".
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_characterSource(mut env: JNIEnv, _this: JObject, json: JString, version: JString, key: JString) -> jstring {
    let mut text = |s: &JString| -> String { env.get_string(s).map(|s| s.into()).unwrap_or_default() };
    let (json, version, key) = (text(&json), text(&version), text(&key));
    let s = match catch_unwind(AssertUnwindSafe(|| kedi_core::guncelleme::character_source(&json, &version, &key))) {
        Ok(Ok((url, sha256))) => format!("ok:{url}\n{sha256}"),
        Ok(Err(m)) => format!("error:{m}"),
        Err(p) => format!("error:{}", panik_metni(p)),
    };
    metin(env, &s)
}

/// Dosya kurulu bir karakterin başka sürümüyse adı, değilse boş metin.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_characterUpdate(mut env: JNIEnv, _this: JObject, files_dir: JString, file: JString) -> jstring {
    let dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let file: String = env.get_string(&file).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| crate::character_update(&PathBuf::from(dir), &PathBuf::from(file))));
    metin(env, &r.ok().flatten().map(|u| u.1).unwrap_or_default())
}

/// "ok:<anahtar>" ya da hata metni.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_updateCharacter(mut env: JNIEnv, _this: JObject, files_dir: JString, file: JString) -> jstring {
    let dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let file: String = env.get_string(&file).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| crate::update_character(&PathBuf::from(dir), &PathBuf::from(file))));
    let s = match r {
        Ok(Ok(k)) => format!("ok:{k}"),
        Ok(Err(m)) => m,
        Err(p) => panik_metni(p),
    };
    metin(env, &s)
}

/// Boş metin: başarılı.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_removeCharacter(mut env: JNIEnv, _this: JObject, files_dir: JString, key: JString) -> jstring {
    let dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let key: String = env.get_string(&key).map(|s| s.into()).unwrap_or_default();
    let r = catch_unwind(AssertUnwindSafe(|| crate::remove_character(&PathBuf::from(dir), &key)));
    let s = match r {
        Ok(Ok(())) => String::new(),
        Ok(Err(m)) => m,
        Err(p) => panik_metni(p),
    };
    metin(env, &s)
}

fn metin(env: JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|j| j.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// Tüy yoksa -1; varsa `x`, `y`, eğim bitleri paketlenir.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_feather(_env: JNIEnv, _this: JObject, h: jlong, sira: jint) -> jlong {
    let Some((x, y, tilt)) = motor(h).and_then(|e| e.feather_at(sira.max(0) as usize)) else { return -1 };
    let kaydir = |v: i32| (v + 0x8000).clamp(0, 0xFFFF) as jlong;
    ((tilt + 2) as jlong) << 32 | kaydir(x) << 16 | kaydir(y)
}

/// Tüy resmi (ARGB piksel dizisi, kenarı `21*scale`). `tilt`: -2..=3.
#[no_mangle]
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_featherImage(
    env: JNIEnv,
    _this: JObject,
    scale: jint,
    tilt: jint,
) -> jni::sys::jintArray {
    let (rgba, _, _) = kedi_core::tuy::image(scale.clamp(1, 8) as u32, tilt.clamp(-2, 3) as i8);
    let px: Vec<jint> = rgba.chunks_exact(4).map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]) as jint).collect();
    let Ok(arr) = env.new_int_array(px.len() as i32) else { return std::ptr::null_mut() };
    if env.set_int_array_region(&arr, 0, &px).is_err() {
        return std::ptr::null_mut();
    }
    arr.into_raw()
}
