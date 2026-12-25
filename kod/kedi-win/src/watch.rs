//! Tam ekran uygulama ve ekran kilidi algılama.
use kedi_core::layout::{Rect, Win};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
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

/// The bounds of the monitor that `hw` is on, and whether the window covers all of it. The desktop and the
/// taskbar do not count.
fn on_monitor(hw: HWND) -> Option<(Rect, bool)> {
    unsafe {
        let mut name = [0u16; 64];
        let n = GetClassNameW(hw, name.as_mut_ptr(), 64);
        let class = String::from_utf16_lossy(&name[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return None;
        }
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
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
        let full = r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
        Some((Rect { l: m.left, t: m.top, r: m.right, b: m.bottom }, full))
    }
}

/// Hidden by Windows while still "visible", for example on another virtual desktop.
fn cloaked(hw: HWND) -> bool {
    let mut v = 0u32;
    let hr = unsafe { DwmGetWindowAttribute(hw, DWMWA_CLOAKED as _, &mut v as *mut u32 as *mut _, 4) };
    hr == 0 && v != 0
}

/// Full screen windows seen in front. One stays covered after the focus moves to another screen, until it closes,
/// shrinks or another window on its monitor comes to the front.
#[derive(Default)]
pub struct FullScreens(Vec<(HWND, Rect)>);

impl FullScreens {
    /// Returns the covered monitors.
    pub fn update(&mut self, own: HWND) -> Vec<Rect> {
        let front = unsafe { GetForegroundWindow() };
        if front != 0 && front != own {
            if let Some((monitor, full)) = on_monitor(front) {
                self.0.retain(|(_, m)| *m != monitor);
                if full {
                    self.0.push((front, monitor));
                }
            }
        }
        self.0.retain(|&(hw, m)| unsafe { IsWindowVisible(hw) != 0 && IsIconic(hw) == 0 } && !cloaked(hw) && on_monitor(hw) == Some((m, true)));
        self.0.iter().map(|(_, m)| *m).collect()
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

/// Local date: year, month (1 to 12), day.
pub fn local_date() -> (u16, u8, u8) {
    unsafe {
        let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        (t.wYear, t.wMonth as u8, t.wDay as u8)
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

unsafe extern "system" fn collect_window(hw: HWND, lp: LPARAM) -> BOOL {
    let list = &mut *(lp as *mut Vec<Win>);
    if IsWindowVisible(hw) == 0 || IsIconic(hw) != 0 {
        return 1;
    }
    let style = GetWindowLongPtrW(hw, GWL_EXSTYLE) as u32;
    // Bubbles, tool tips and our own overlays are no windows to stand on, and what the mouse goes through hides nothing.
    if style & (WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT) != 0 || cloaked(hw) {
        return 1;
    }
    // Invisible sheets of recorders and overlays.
    if style & WS_EX_TOPMOST != 0 && style & WS_EX_NOACTIVATE != 0 {
        return 1;
    }
    let (mut alpha, mut flags) = (255u8, 0u32);
    if style & WS_EX_LAYERED != 0 && GetLayeredWindowAttributes(hw, std::ptr::null_mut(), &mut alpha, &mut flags) != 0 && flags & LWA_ALPHA != 0 && alpha == 0 {
        return 1;
    }
    let mut name = [0u16; 64];
    let n = GetClassNameW(hw, name.as_mut_ptr(), 64);
    if matches!(String::from_utf16_lossy(&name[..n.max(0) as usize]).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "MyFellowsOverlay") {
        return 1;
    }
    // The frame that is seen, without the invisible border around it.
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let ok = DwmGetWindowAttribute(hw, DWMWA_EXTENDED_FRAME_BOUNDS as _, &mut r as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32) == 0;
    if (ok || GetWindowRect(hw, &mut r) != 0) && r.right - r.left > 1 && r.bottom - r.top > 1 {
        list.push(Win { id: hw as u64, rect: Rect { l: r.left, t: r.top, r: r.right, b: r.bottom } });
    }
    1
}

/// The windows of all programs, front to back.
pub fn windows() -> Vec<Win> {
    let mut list: Vec<Win> = Vec::new();
    unsafe {
        EnumWindows(Some(collect_window), &mut list as *mut Vec<Win> as LPARAM);
    }
    list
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
