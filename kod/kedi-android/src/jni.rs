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
pub extern "system" fn Java_com_etiyar_kedimasaustu_Native_touch(_env: JNIEnv, _this: JObject, h: jlong, x: jfloat, y: jfloat) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.touch(x, y))) {
            hata_yaz(panik_metni(p));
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
) {
    if let Some(e) = motor(h) {
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| e.set_features(pair != 0, care != 0, clock != 0, shock != 0, dim != 0, gestures != 0))) {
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
