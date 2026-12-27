//! Saydam, tıklamayı geçiren, her zaman üstte duran katmanlı pencere.
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use kedi_core::layout::{Monitor, Rect};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Ekran, ayar ya da DPI değişti: ana döngü pencereyi yeniden yerleştirir.
pub static LAYOUT_DIRTY: AtomicBool = AtomicBool::new(false);

/// Presses and releases of the left button over our windows, with the time they arrived.
static BUTTON: Mutex<Vec<(bool, Instant)>> = Mutex::new(Vec::new());

pub fn take_button_messages() -> Vec<(bool, Instant)> {
    BUTTON.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default()
}

/// Sleeps, but not through a mouse button.
pub fn wait(ms: u32) {
    unsafe {
        MsgWaitForMultipleObjects(0, null(), 0, ms, QS_MOUSEBUTTON);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn set_dpi_aware() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

unsafe extern "system" fn collect_monitor(mon: HMONITOR, _dc: HDC, _r: *mut RECT, lp: LPARAM) -> BOOL {
    let list = &mut *(lp as *mut Vec<Monitor>);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(mon, &mut mi) != 0 {
        let rect = |r: RECT| Rect { l: r.left, t: r.top, r: r.right, b: r.bottom };
        list.push(Monitor { bounds: rect(mi.rcMonitor), work: rect(mi.rcWork), primary: mi.dwFlags & MONITORINFOF_PRIMARY != 0 });
    }
    1
}

/// Every monitor of the virtual desktop.
pub fn monitors() -> Vec<Monitor> {
    let mut list: Vec<Monitor> = Vec::new();
    unsafe {
        EnumDisplayMonitors(0, null(), Some(collect_monitor), &mut list as *mut Vec<Monitor> as LPARAM);
    }
    list
}

/// Birincil monitörün çalışma alanı (görev çubuğu hariç): (sol, üst, sağ, alt).
pub fn work_area() -> (i32, i32, i32, i32) {
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as *mut c_void, 0);
    }
    kedi_core::layout::normalize_work_area(r.left, r.top, r.right, r.bottom)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
            LAYOUT_DIRTY.store(true, Ordering::Relaxed);
            0
        }
        // The second press of a double click arrives under its own name when the window class asks for it; ours does not.
        WM_LBUTTONDOWN | WM_LBUTTONUP => {
            if let Ok(mut b) = BUTTON.lock() {
                b.push((msg == WM_LBUTTONDOWN, Instant::now()));
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn create_overlay(w: i32, h: i32, x: i32, y: i32) -> HWND {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide("MyFellowsOverlay");
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = hinst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let title = wide("My Fellows");
        let ex =
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
        let hwnd = CreateWindowExW(
            ex,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            0,
            0,
            hinst,
            null(),
        );
        if hwnd != 0 {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        hwnd
    }
}

/// Görev çubuğunun üstüne çıkmasına karşı: boyutu ve yeri değiştirmeden üstte tut.
pub fn keep_on_top(hwnd: HWND) {
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// How much the system enlarges things on the main screen (1.25 at 125 %).
pub fn main_scale() -> f32 {
    let (mut x, mut y) = (96, 96);
    unsafe {
        // The main screen holds the point (0, 0).
        let m = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    }
    (x as f32 / 96.0).clamp(1.0, 5.0)
}

/// The scale of the screen the window is on (100, 125, 150...).
pub fn screen_percent(hwnd: HWND) -> u32 {
    unsafe { GetDpiForWindow(hwnd) * 100 / 96 }
}

pub fn set_visible(hwnd: HWND, visible: bool) {
    unsafe {
        ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}

/// `true`: pencere fare olaylarını alır (kedinin üstündeyken). `false`: her şey altına geçer.
pub fn set_hittable(hwnd: HWND, hittable: bool) {
    unsafe {
        let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let flag = WS_EX_TRANSPARENT as isize;
        let new = if hittable { cur & !flag } else { cur | flag };
        if new != cur {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new);
        }
    }
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

/// Sol fare düğmesi şu anda basılı mı (herhangi bir pencerede).
pub fn left_button_down() -> bool {
    // The system tells about the button of the hand, the messages about its meaning: they differ for left-handed users.
    unsafe {
        let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        (GetAsyncKeyState(key as i32) as u16 & 0x8000) != 0
    }
}

/// Pencereyi ekranda `(x, y)` konumuna koyup BGRA (önceden çarpılmış alfa) tamponu basar.
pub fn present_at(hwnd: HWND, bgra: &[u8], w: i32, h: i32, x: i32, y: i32) {
    if hwnd == 0 || bgra.len() < (w * h * 4) as usize {
        return;
    }
    unsafe {
        let screen = GetDC(0);
        let mem = CreateCompatibleDC(screen);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let bmp = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if bmp != 0 && !bits.is_null() {
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, (w * h * 4) as usize);
            let old = SelectObject(mem, bmp);
            let size = SIZE { cx: w, cy: h };
            let src = POINT { x: 0, y: 0 };
            let dst = POINT { x, y };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(hwnd, screen, &dst, &size, mem, &src, 0, &blend, ULW_ALPHA);
            SelectObject(mem, old);
            DeleteObject(bmp);
        }
        DeleteDC(mem);
        ReleaseDC(0, screen);
    }
}

/// Bekleyen pencere iletilerini işler. Çıkış iletisi gelirse `false` döner.
pub fn pump() -> bool {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                return false;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    true
}

/// Bir klasörü Windows Gezgini'nde açar (karakter ekleme için `karakterler`).
pub fn open_folder(path: &std::path::Path) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let verb = wide("open");
    let target = wide(&path.to_string_lossy());
    unsafe {
        ShellExecuteW(0, verb.as_ptr(), target.as_ptr(), null(), null(), SW_SHOWNORMAL as i32);
    }
}

/// Bir web adresini varsayılan tarayıcıda açar. Yalnız https adresleri açılır.
pub fn open_url(url: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    if !url.starts_with("https://") {
        return;
    }
    let verb = wide("open");
    let target = wide(url);
    unsafe {
        ShellExecuteW(0, verb.as_ptr(), target.as_ptr(), null(), null(), SW_SHOWNORMAL as i32);
    }
}

/// Windows arayüzünün dili Türkçe mi?
pub fn system_is_turkish() -> bool {
    const LANG_TURKISH: u16 = 0x1f;
    unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == LANG_TURKISH }
}
