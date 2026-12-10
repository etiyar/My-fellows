//! Tam ekran uygulama ve ekran kilidi algılama.
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::StationsAndDesktops::*;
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

/// Öndeki pencere (masaüstü ve kendimiz hariç) bir monitörü tamamen kaplıyor mu?
pub fn foreground_is_fullscreen(own: HWND) -> bool {
    unsafe {
        let hw = GetForegroundWindow();
        if hw == 0 || hw == own {
            return false;
        }
        let mut name = [0u16; 64];
        let n = GetClassNameW(hw, name.as_mut_ptr(), 64);
        let class = String::from_utf16_lossy(&name[..n.max(0) as usize]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hw, &mut r) == 0 {
            return false;
        }
        let mon = MonitorFromWindow(hw, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}
