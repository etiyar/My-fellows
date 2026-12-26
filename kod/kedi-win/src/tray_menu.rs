//! Tepsi simgesine tıklayınca açılan koyu menü penceresi. Çizimi `kedi_core::menu` yapar;
//! bu dosya yalnız pencereyi imlecin yanında açar, tıklanan satırı bildirir ve kapatır.
use kedi_core::menu::{self, Row};
use std::mem::size_of;
use std::ptr::null;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

struct Durum {
    hwnd: HWND,
    satirlar: Vec<Row>,
    uzerinde: Option<(usize, usize)>,
    olcek: f32,
    secilen: Option<(usize, usize)>,
}

static DURUM: Mutex<Durum> = Mutex::new(Durum { hwnd: 0, satirlar: Vec::new(), uzerinde: None, olcek: 1.0, secilen: None });

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Tıklanan (satır, düğme), bir kez döner.
pub fn poll() -> Option<(usize, usize)> {
    DURUM.lock().ok()?.secilen.take()
}

/// Menüyü imlecin yanında açar. Kilit, pencere çağrılarından önce bırakılır (iletiler eşzamanlı gelir).
pub fn ac(satirlar: Vec<Row>) {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let dpi = (GetDpiForSystem() as i32).max(96);
        let olcek = dpi as f32 / 96.0;
        let (lw, lh) = menu::size(&satirlar);
        let (w, h) = ((lw as f32 * olcek).round() as i32, (lh as f32 * olcek).round() as i32);
        let mut alan: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut alan as *mut _ as *mut _, 0);
        let x = (p.x - w / 2).min(alan.right - w - 4).max(alan.left + 4);
        let y = (p.y - h).min(alan.bottom - h - 4).max(alan.top + 4);
        let mut hwnd = DURUM.lock().map(|d| d.hwnd).unwrap_or(0);
        if hwnd == 0 {
            hwnd = olustur();
        }
        if let Ok(mut d) = DURUM.lock() {
            d.hwnd = hwnd;
            d.satirlar = satirlar;
            d.uzerinde = None;
            d.olcek = olcek;
        }
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW);
        // Öne almazsak dışarı tıklayınca kapanma bildirimi gelmez.
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

unsafe fn olustur() -> HWND {
    let hinst = GetModuleHandleW(null());
    let sinif = wide("MyFellowsMenu");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(wndproc);
    wc.hInstance = hinst;
    wc.lpszClassName = sinif.as_ptr();
    wc.hCursor = LoadCursorW(0, IDC_ARROW);
    RegisterClassW(&wc);
    CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, sinif.as_ptr(), sinif.as_ptr(), WS_POPUP, 0, 0, 1, 1, 0, 0, hinst, null())
}

unsafe fn ciz(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    if let Ok(d) = DURUM.lock() {
        let (bgra, w, h) = menu::draw(&d.satirlar, d.uzerinde, d.olcek);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        StretchDIBits(hdc, 0, 0, w, h, 0, 0, w, h, bgra.as_ptr() as *const _, &bmi, DIB_RGB_COLORS, SRCCOPY);
    }
    EndPaint(hwnd, &ps);
}

/// Açık menünün içeriğini yeniler: düğmeye tıklayınca menü kapanmadan durum görünür.
pub fn guncelle(satirlar: Vec<Row>) {
    let hwnd = DURUM
        .lock()
        .map(|mut d| {
            d.satirlar = satirlar;
            d.hwnd
        })
        .unwrap_or(0);
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

/// İletideki konumdaki yer.
unsafe fn satir(lp: LPARAM) -> Option<(usize, usize)> {
    let x = (lp & 0xFFFF) as u16 as i16 as i32;
    let y = ((lp >> 16) & 0xFFFF) as u16 as i16 as i32;
    DURUM.lock().ok().and_then(|d| {
        let s = d.olcek.max(0.5);
        menu::hit(&d.satirlar, (x as f32 / s) as i32, (y as f32 / s) as i32)
    })
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            ciz(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            let yeni = satir(lp);
            let degisti = DURUM.lock().map(|mut d| std::mem::replace(&mut d.uzerinde, yeni) != yeni).unwrap_or(false);
            if degisti {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONUP | WM_RBUTTONUP => {
            if let Some(yer) = satir(lp) {
                let mut kapat = true;
                if let Ok(mut d) = DURUM.lock() {
                    d.secilen = Some(yer);
                    kapat = !matches!(d.satirlar.get(yer.0), Some(Row::Tags(..)));
                }
                if kapat {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            0
        }
        WM_ACTIVATE if (wp & 0xFFFF) as u32 == WA_INACTIVE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_KEYDOWN if wp as u16 == VK_ESCAPE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
