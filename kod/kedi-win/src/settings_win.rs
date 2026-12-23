//! Ayarlar penceresi: çizimi ve fare davranışı çekirdekteki `kedi_core::panel` yapar.
//! Bu dosya yalnızca bir Win32 penceresi açar, panelin pikselini tam sayı katıyla büyütüp
//! gösterir ve fare iletilerini panele aktarır. Pencere açık kalır, her tıklama anında uygulanır.
use kedi_core::panel::Panel;
use kedi_core::settings::Settings;
use std::mem::size_of;
use std::ptr::null;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub use kedi_core::panel::PanelEvent as SettingsEvent;

/// windows-sys 0.52 bu iletiyi vermiyor (winuser.h değeri).
const WM_MOUSELEAVE: u32 = 0x02A3;

static EVENTS: Mutex<Vec<SettingsEvent>> = Mutex::new(Vec::new());

struct Ctx {
    panel: Panel,
    /// Sanal pikselin ekrandaki kat sayısı.
    scale: i32,
    tracking: bool,
}

static CTX: Mutex<Option<Ctx>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Pencere başlığını seçili dile çevirir.
pub fn retitle(hwnd: HWND) {
    let ad = wide(kedi_core::dil::t("My Fellows, Ayarlar"));
    unsafe {
        SetWindowTextW(hwnd, ad.as_ptr());
    }
}

/// Sıradaki olayı döndürür (yoksa `None`).
pub fn poll() -> Option<SettingsEvent> {
    let mut v = EVENTS.lock().ok()?;
    if v.is_empty() {
        None
    } else {
        Some(v.remove(0))
    }
}

fn push_all(evs: Vec<SettingsEvent>) {
    if evs.is_empty() {
        return;
    }
    if let Ok(mut v) = EVENTS.lock() {
        for ev in evs {
            // Sürgü sürüklenirken olay yağmasın: aynı sürgünün bekleyen olayı yenisiyle değişir.
            if let SettingsEvent::Trait(c, i, _) = ev {
                v.retain(|e| !matches!(e, SettingsEvent::Trait(c2, i2, _) if *c2 == c && *i2 == i));
            }
            v.push(ev);
        }
    }
}

/// Fare iletisinin konumunu sanal piksele çevirir (yakalamada pencere dışı negatif olabilir).
fn virt(lp: LPARAM, scale: i32) -> (i32, i32) {
    let x = (lp & 0xFFFF) as u16 as i16 as i32;
    let y = ((lp >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x.div_euclid(scale), y.div_euclid(scale))
}

unsafe fn paint(hwnd: HWND, ctx: &mut Ctx) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let (w, h) = ctx.panel.size();
    let s = ctx.scale;
    let pixels = ctx.panel.render().to_vec();
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h; // yukarıdan aşağı
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(hdc, COLORONCOLOR);
    StretchDIBits(
        hdc,
        0,
        0,
        w * s,
        h * s,
        0,
        0,
        w,
        h,
        pixels.as_ptr() as *const _,
        &bmi,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
    EndPaint(hwnd, &ps);
}

/// Panelde değişiklik olduysa pencereyi yeniden çizdirir.
unsafe fn refresh_if_dirty(hwnd: HWND, ctx: &mut Ctx) {
    if ctx.panel.take_dirty() {
        InvalidateRect(hwnd, null(), 0);
    }
}

/// Pencereye bırakılan `.karakter` dosyalarını `karakterler` klasörüne kopyalar; klasör izlendiği için
/// kurulum (ya da güncelleme sorusu) kendiliğinden gelir.
unsafe fn birakilanlari_al(drop: HDROP) {
    let dir = std::env::current_exe()
        .map(|e| e.with_file_name("karakterler"))
        .unwrap_or_else(|_| std::path::PathBuf::from("karakterler"));
    let adet = DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0);
    for i in 0..adet {
        let mut yol = [0u16; 1024];
        let n = DragQueryFileW(drop, i, yol.as_mut_ptr(), yol.len() as u32) as usize;
        let kaynak = std::path::PathBuf::from(String::from_utf16_lossy(&yol[..n]));
        let karakter = kaynak.extension().is_some_and(|e| e.eq_ignore_ascii_case("karakter"));
        if let (true, Some(ad)) = (karakter, kaynak.file_name()) {
            let hedef = dir.join(ad);
            if hedef != kaynak {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::copy(&kaynak, hedef);
            }
        }
    }
    DragFinish(drop);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    paint(hwnd, ctx);
                    return 0;
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_MOUSEMOVE => {
            let mut evs = Vec::new();
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    if !ctx.tracking {
                        let mut t = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut t);
                        ctx.tracking = true;
                    }
                    let (x, y) = virt(lp, ctx.scale);
                    evs = ctx.panel.mouse_move(x, y);
                    refresh_if_dirty(hwnd, ctx);
                }
            }
            push_all(evs);
            0
        }
        WM_MOUSELEAVE => {
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    ctx.tracking = false;
                    ctx.panel.mouse_leave();
                    refresh_if_dirty(hwnd, ctx);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            let mut evs = Vec::new();
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    let (x, y) = virt(lp, ctx.scale);
                    evs = ctx.panel.mouse_down(x, y);
                    refresh_if_dirty(hwnd, ctx);
                }
            }
            push_all(evs);
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            let mut evs = Vec::new();
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    let (x, y) = virt(lp, ctx.scale);
                    evs = ctx.panel.mouse_up(x, y);
                    refresh_if_dirty(hwnd, ctx);
                }
            }
            push_all(evs);
            0
        }
        WM_MOUSEWHEEL => {
            // Tekerlek: bir çentik 24 sanal piksel kaydırır.
            let delta = ((wp >> 16) & 0xFFFF) as u16 as i16 as i32;
            if let Ok(mut g) = CTX.lock() {
                if let Some(ctx) = g.as_mut() {
                    ctx.panel.scroll(-delta / 120 * 24);
                    refresh_if_dirty(hwnd, ctx);
                }
            }
            0
        }
        WM_DROPFILES => {
            birakilanlari_al(wp as HDROP);
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Panele dışarıdan dokunur (karakter listesi, kaldırılanlar, çalışan uygulamalar, etkin mod).
/// Değişiklik varsa pencere yeniden çizilir.
pub fn with_panel<F: FnOnce(&mut Panel)>(hwnd: HWND, f: F) {
    if let Ok(mut g) = CTX.lock() {
        if let Some(ctx) = g.as_mut() {
            f(&mut ctx.panel);
            unsafe { refresh_if_dirty(hwnd, ctx) };
        }
    }
}

/// Pencereyi gizli olarak oluşturur. `cats`: karakter bilgileri (anahtar, ad, yetenekler), `cat_icons`: simge renkleri.
pub fn create(
    settings: &Settings,
    cats: &[kedi_core::panel::CatInfo],
    cat_icons: &[kedi_core::pet::IconStyle],
    cat_thumbs: &[Option<kedi_core::pet::Thumb>],
    autostart_on: bool,
) -> HWND {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide("MyFellowsAyarlar");
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = hinst;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(0, IDC_ARROW);
        // Uygulama ikonu exe kaynağından (kedi-win/ikon). Yoksa varsayılan simge kalır.
        wc.hIcon = LoadIconW(hinst, 1 as *const u16);
        RegisterClassW(&wc);

        let mut panel = Panel::new(settings, cats, autostart_on);
        panel.set_icons(cat_icons);
        panel.set_thumbs(cat_thumbs);
        let (vw, vh) = panel.size();
        let dpi = (GetDpiForSystem() as i32).max(96);
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        // Katsayı: 100% ekranda 2, 150% ekranda 3; ekrana sığmıyorsa küçülür.
        let mut scale = ((dpi * 2 + 48) / 96).max(1);
        while scale > 1 && (vw * scale > sx * 9 / 10 || vh * scale > sy * 85 / 100) {
            scale -= 1;
        }
        let style = (WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX) as u32;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: vw * scale,
            bottom: vh * scale,
        };
        AdjustWindowRect(&mut r, style, 0);
        let (ww, wh) = (r.right - r.left, r.bottom - r.top);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(kedi_core::dil::t("My Fellows, Ayarlar")).as_ptr(),
            style,
            (sx - ww) / 2,
            (sy - wh) / 2,
            ww,
            wh,
            0,
            0,
            hinst,
            null(),
        );
        if hwnd == 0 {
            return 0;
        }
        theme_title_bar(hwnd);
        if let Ok(mut g) = CTX.lock() {
            *g = Some(Ctx {
                panel,
                scale,
                tracking: false,
            });
        }
        hwnd
    }
}

/// Pencereyi gösterir ve öne getirir.
pub fn open(hwnd: HWND) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        DragAcceptFiles(hwnd, 1);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

/// Başlık çubuğunu panelin renklerine boyar (Windows 11). Eski Windows'ta çağrı sessizce başarısız
/// olur ve çubuk sistem rengiyle kalır.
fn theme_title_bar(hwnd: HWND) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    // COLORREF = 0x00BBGGRR
    let rgb = |r: u32, g: u32, b: u32| (b << 16) | (g << 8) | r;
    let caption = rgb(26, 25, 24); // panel zemini
    let text = rgb(208, 204, 198); // yazı
    let border = rgb(74, 68, 62);
    unsafe {
        for (attr, value) in [(34u32, border), (35u32, caption), (36u32, text)] {
            DwmSetWindowAttribute(hwnd, attr as _, &value as *const u32 as *const _, 4);
        }
    }
}
