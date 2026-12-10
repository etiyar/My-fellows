use kedi_core::pack::Pack;
use std::fs;

fn write_png(path: &std::path::Path, w: u32, h: u32) {
    let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]));
    img.save(path).unwrap();
}

fn runtime(frame_w: u32, frame_count: u32) -> String {
    format!(
        r#"{{"clips":{{"walk_right":{{"sheet":"sheets/w.png","frame_w":{frame_w},"frame_h":4,"frame_count":{frame_count},"ground_y":3,"frame_ms":110,"loop":true,"facing":"right"}}}}}}"#
    )
}

#[test]
fn loads_valid_clip() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("sheets")).unwrap();
    write_png(&d.path().join("sheets/w.png"), 8, 4);
    fs::write(d.path().join("runtime.json"), runtime(4, 2)).unwrap();
    let (p, w) = Pack::load(d.path());
    assert!(w.is_empty(), "{w:?}");
    let c = p.get("walk_right").unwrap();
    assert_eq!(c.frame_count, 2);
    assert_eq!(c.rgba.len(), 8 * 4 * 4);
}
#[test]
fn missing_sheet_is_skipped_with_warning() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("runtime.json"), runtime(4, 2)).unwrap();
    let (p, w) = Pack::load(d.path());
    assert!(!p.has("walk_right"));
    assert_eq!(w.len(), 1);
}
#[test]
fn bad_dimensions_skipped() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("sheets")).unwrap();
    write_png(&d.path().join("sheets/w.png"), 10, 4);
    fs::write(d.path().join("runtime.json"), runtime(4, 2)).unwrap();
    let (p, w) = Pack::load(d.path());
    assert!(!p.has("walk_right"));
    assert_eq!(w.len(), 1);
}
#[test]
fn broken_runtime_json_does_not_panic() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("runtime.json"), "{ bozuk").unwrap();
    let (p, w) = Pack::load(d.path());
    assert!(p.clips.is_empty());
    assert_eq!(w.len(), 1);
}

#[test]
fn reads_optional_ground_speed() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("sheets")).unwrap();
    write_png(&d.path().join("sheets/w.png"), 8, 4);
    let json = runtime(4, 2).replace(
        r#""facing":"right""#,
        r#""facing":"right","ground_speed_px_s":41.5"#,
    );
    fs::write(d.path().join("runtime.json"), json).unwrap();
    let (p, w) = Pack::load(d.path());
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(p.get("walk_right").unwrap().ground_speed, Some(41.5));
}
