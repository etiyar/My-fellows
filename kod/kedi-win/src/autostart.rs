//! "Windows ile başlat": HKCU\...\Run altına değer yazar ya da siler. Yönetici hakkı gerekmez.
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "MyFellows";
/// 0.6 ve öncesinin adı.
const ESKI_AD: &str = "KediMasaustu";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_enabled() -> bool {
    deger_var(NAME)
}

/// Uygulamanın adı değişti: eski ada yazılmış "Windows ile başlat" değeri yeni exe'ye taşınır.
/// Taşınmazsa Windows açılışta eski exe'yi başlatır.
pub fn eski_adi_tasi() {
    if deger_var(ESKI_AD) {
        set_enabled(true);
        sil(ESKI_AD);
    }
}

fn deger_var(ad: &str) -> bool {
    unsafe {
        let mut key: HKEY = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(KEY).as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut key,
        ) != ERROR_SUCCESS
        {
            return false;
        }
        let mut len: u32 = 0;
        let r = RegQueryValueExW(
            key,
            wide(ad).as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut len,
        );
        RegCloseKey(key);
        r == ERROR_SUCCESS
    }
}

pub fn set_enabled(on: bool) {
    if !on {
        // Eski ada yazılmış değer de kalkar, yoksa kapatılan ayar geri gelir.
        sil(ESKI_AD);
        return sil(NAME);
    }
    unsafe {
        let mut key: HKEY = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(KEY).as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut key,
        ) != ERROR_SUCCESS
        {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let v = wide(&format!("\"{}\"", exe.display()));
            RegSetValueExW(key, wide(NAME).as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32);
        }
        RegCloseKey(key);
    }
}

fn sil(ad: &str) {
    unsafe {
        let mut key: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), 0, KEY_SET_VALUE, &mut key) == ERROR_SUCCESS {
            RegDeleteValueW(key, wide(ad).as_ptr());
            RegCloseKey(key);
        }
    }
}
