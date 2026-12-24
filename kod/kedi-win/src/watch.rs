//! Tam ekran uygulama ve ekran kilidi algılama.
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::StationsAndDesktops::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Giriş masaüstü açılamıyorsa oturum kilitli (ya da güvenli masaüstü açık) demektir.
pub fn session_locked() -> bool {
    unsafe {
        let d = OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP);
        if d == 0 {
            true
        } else {
            CloseDesktop(d);
            false
        }
    }
}

/// The monitor (left, top, right, bottom) that the foreground window covers completely, if any.
/// The desktop and our own window do not count.
pub fn fullscreen_monitor(own: HWND) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let hw = GetForegroundWindow();
        if hw == 0 || hw == own {
            return None;
        }
        let mut name = [0u16; 64];
        let n = GetClassNameW(hw, name.as_mut_ptr(), 64);
        let class = String::from_utf16_lossy(&name[..n.max(0) as usize]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hw, &mut r) == 0 {
            return None;
        }
        let mon = MonitorFromWindow(hw, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return None;
        }
        let m = mi.rcMonitor;
        (r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom)
            .then_some((m.left, m.top, m.right, m.bottom))
    }
}

/// Yerel saat: (günün dakikası, hafta günü 0 = Pazartesi).
pub fn local_clock() -> (u16, u8) {
    unsafe {
        let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        // wDayOfWeek: 0 Pazar. Pazartesi 0 olacak biçimde çevrilir.
        let wd = ((t.wDayOfWeek as u8) + 6) % 7;
        (t.wHour * 60 + t.wMinute, wd)
    }
}

/// Pencerenin sahibi programın exe adı (küçük harf), bulunamazsa None.
fn exe_of(hw: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hw, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == 0 {
            return None;
        }
        let mut buf = [0u16; 520];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..n as usize]);
        path.rsplit(['\\', '/']).next().map(|s| s.to_lowercase())
    }
}

/// Öndeki programın exe adı (kendimiz hariç).
pub fn foreground_exe(own: HWND) -> Option<String> {
    let hw = unsafe { GetForegroundWindow() };
    if hw == 0 || hw == own {
        return None;
    }
    exe_of(hw)
}

unsafe extern "system" fn collect(hw: HWND, lp: LPARAM) -> BOOL {
    let v = &mut *(lp as *mut Vec<String>);
    if IsWindowVisible(hw) != 0 && GetWindowTextLengthW(hw) > 0 {
        if let Some(e) = exe_of(hw) {
            if !v.contains(&e) {
                v.push(e);
            }
        }
    }
    1
}

/// Görünür penceresi olan çalışan programların exe adları (sıralı). Uygulama kuralı seçimi için.
pub fn running_apps() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    unsafe {
        EnumWindows(Some(collect), &mut v as *mut Vec<String> as LPARAM);
    }
    v.sort();
    v
}

/// (pil yüzdesi, fişte mi). Pili olmayan ya da bildirmeyen cihazda yüzde `None`.
pub fn power() -> (Option<u8>, bool) {
    // Güvenli: yapı sıfırlanmış olarak verilir, çağrı yalnız onu doldurur.
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } == 0 {
        return (None, false);
    }
    // BatteryFlag 128: pil yok. BatteryLifePercent 255: bilinmiyor.
    let pct = (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent);
    (pct, s.ACLineStatus == 1)
}
