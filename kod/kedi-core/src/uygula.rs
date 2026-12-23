//! Etkin modu ve karakter ayarlarını kedilere uygular; ekran düzeni hesapları (kabuktan bağımsız,
//! testlenebilir).
use crate::behavior::Cat;
use crate::modlar::Effective;
use crate::settings::{Frequency, FlightArea, Settings};

/// Bir karakterin çizim ölçeği (dünya ölçeğinin katı olabilir, kesirli da olabilir).
pub fn draw_scale(settings: &Settings, eff: &Effective, key: &str) -> f32 {
    eff.size_for(settings.cat(key).size, settings.scale) as f32 / 10.0
}

/// Uçuş alanına göre en büyük yükseklik (sprite pikseli). `work_h_px`: çalışma alanı yüksekliği (ekran pikseli).
pub fn max_alt(area: FlightArea, sit_h: u32, canvas_h: u32, draw: f32, work_h_px: i32) -> f32 {
    let draw = draw.max(0.1);
    match area {
        FlightArea::Ground => 0.0,
        FlightArea::Low => 2.0 * sit_h as f32,
        FlightArea::Half => (work_h_px as f32 / 2.0) / draw,
        FlightArea::Full => (work_h_px as f32 - canvas_h as f32 * draw - 8.0) / draw,
    }
    .max(0.0)
}

/// Her kediye etkin ayarları uygular: boyut oranı, uçuş alanı, kaçış, uyku, fare ve top oyunu,
/// görünürlük (mod gizliyse karakter pasif sayılmaz; gizleme kabukta pencereyle yapılır).
pub fn apply(cats: &mut [Cat], settings: &Settings, eff: &Effective, work_h_px: i32) {
    let world = settings.scale.max(1) as f32;
    for c in cats.iter_mut() {
        let key = c.name.clone();
        let cs = settings.cat(&key);
        let draw = draw_scale(settings, eff, &key);
        c.set_size_ratio(draw / world);
        c.set_max_alt(max_alt(cs.area, c.sit_h(), c.canvas_h(), draw, work_h_px));
        c.set_flee(eff.flee);
        c.set_force_sleep(eff.sleep);
        c.set_mouse_play(eff.mouse_play);
        c.set_ball_play(eff.ball_play);
        // İş odağında ve uyku modunda yerde ateş çıkmaz.
        c.set_strafe(if eff.flee || eff.sleep { Frequency::Off } else { settings.strafe });
    }
}

/// Üst pencerenin yüksekliği (ekran pikseli): en yüksek etkin karakter, uçuş payı ve zemin ofseti dahil.
/// Çalışma alanı yüksekliğini aşmaz.
pub fn overlay_h(cats: &[Cat], settings: &Settings, eff: &Effective, work_h_px: i32) -> i32 {
    let mut need = 64.0f32;
    for c in cats.iter().filter(|c| c.is_active()) {
        let draw = draw_scale(settings, eff, &c.name);
        let top = (c.canvas_h() as f32 + c.max_alt_px()) * draw;
        need = need.max(top);
    }
    // Yatağa ya da kutuya atlarken karakter kenarın üstüne çıkar.
    let kenar = settings
        .objects
        .iter()
        .filter(|o| o.enabled)
        .filter_map(|o| crate::objeler::def(&o.id).and_then(|d| d.rim(o.size_pct)))
        .fold(0.0f32, f32::max);
    if kenar > 0.0 {
        let otur = cats.iter().filter(|c| c.is_active()).map(|c| c.sit_h() as f32 * draw_scale(settings, eff, &c.name)).fold(0.0f32, f32::max);
        // Yan oturuşta kuyruk ve kulak önden oturuştan biraz yüksektir.
        need = need.max(otur * 1.1 + (kenar + crate::behavior::HOP_PAY + 1.0) * settings.scale.max(1) as f32);
    }
    let h = need.ceil() as i32 + 8 + (-settings.ground_offset).max(0);
    h.min(work_h_px.max(64))
}
