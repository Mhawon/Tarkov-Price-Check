//! Détection sur des images dessinées, et OCR sur la capture publique de la v1.

use tpc_vision::*;

const BAR: [u8; 3] = [25, 27, 27];
const RED: [u8; 3] = [70, 12, 14];
const WHITE: [u8; 3] = [220, 220, 220];

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: [10, 12, 14, 255].repeat(w * h),
        }
    }
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, [r, g, b]: [u8; 3]) {
        for py in y..(y + h).min(self.h) {
            for px in x..(x + w).min(self.w) {
                let i = (py * self.w + px) * 4;
                self.px[i..i + 3].copy_from_slice(&[b, g, r]);
            }
        }
    }
    /// Fenêtre d'inspection dont la barre mesure `s` pixels de haut.
    fn window(&mut self, x: usize, y: usize, s: usize, bar: [u8; 3], cross: bool, lens: bool) {
        self.rect(x, y, s * 40, s * 20, [0, 0, 0]);
        self.rect(x, y, s * 40, s, bar);
        if lens {
            self.rect(x + s / 2, y + s / 4, s / 2, s / 2, WHITE);
        }
        self.rect(x + s * 3 / 2, y + s / 4, s * 6, s / 2, WHITE);
        if cross {
            self.rect(x + s * 38, y + s / 10, s * 5 / 4, s * 4 / 5, RED);
        }
    }
    fn find(&self) -> Vec<(usize, usize, usize)> {
        let frame = Frame::new(&self.px, self.w, self.h, self.w * 4, PixelFormat::Bgra).unwrap();
        find_title_bars(&frame)
            .iter()
            .map(|b| (b.x, b.y, b.height))
            .collect()
    }
}

#[test]
fn finds_the_bar_at_every_size() {
    for (w, h, s) in [
        (1280, 720, 12),
        (1920, 1080, 20),
        (3440, 1440, 26),
        (3840, 2160, 39),
    ] {
        let mut c = Canvas::new(w, h);
        c.window(101, 57, s, BAR, true, true);
        assert_eq!(c.find(), [(101, 57, s)], "{w}x{h}");
    }
}

#[test]
fn front_window_comes_first() {
    let mut c = Canvas::new(3440, 1440);
    c.window(900, 400, 26, BAR, true, true);
    c.window(953, 453, 26, BAR, true, true);
    assert_eq!(c.find(), [(953, 453, 26), (900, 400, 26)]);
}

#[test]
fn works_against_the_screen_edges() {
    let mut c = Canvas::new(1040, 700);
    c.window(0, 0, 26, BAR, true, true);
    assert_eq!(c.find(), [(0, 0, 26)]);
}

#[test]
fn rejects_lookalikes() {
    for (bar, cross, lens) in [
        ([34, 35, 36], true, true),
        (BAR, false, true),
        (BAR, true, false),
    ] {
        let mut c = Canvas::new(1920, 1080);
        c.window(100, 100, 20, bar, cross, lens);
        assert!(c.find().is_empty(), "{bar:?} {cross} {lens}");
    }
    let mut c = Canvas::new(1920, 1080);
    c.rect(0, 0, 1920, 1080, BAR);
    assert!(c.find().is_empty());
}

/// Le fond du menu du bas est un dégradé qui passe par la couleur de la barre.
#[test]
fn rejects_gradients() {
    let mut c = Canvas::new(1920, 1080);
    for i in 0..20 {
        c.rect(200 + i * 12, 900 + i, 800, 1, BAR);
    }
    c.rect(470, 903, 100, 10, WHITE);
    c.rect(205, 905, 5, 5, WHITE);
    c.rect(1205, 902, 20, 16, RED);
    assert!(c.find().is_empty());
}

#[test]
fn frame_checks_its_buffer() {
    let data = [0; 64];
    assert!(Frame::new(&data, 4, 4, 16, PixelFormat::Rgba).is_some());
    assert!(Frame::new(&data, 4, 5, 16, PixelFormat::Rgba).is_none());
    assert!(Frame::new(&data, 4, 4, 15, PixelFormat::Rgba).is_none());
    assert!(Frame::new(&data, 0, 4, 16, PixelFormat::Rgba).is_none());
    assert!(Frame::new(&data, 4, 0, 16, PixelFormat::Rgba).is_none());
}

#[test]
fn reads_a_real_title() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let reader = Reader::from_files(
        format!("{root}/assets/models/ppocrv6_small_rec.onnx"),
        format!("{root}/assets/models/ppocrv6_small_rec.txt"),
    )
    .unwrap();
    let image = image::open(format!(
        "{root}/crates/vision/tests/fixtures/v1-overlay.png"
    ))
    .unwrap()
    .to_rgba8();
    let (w, h) = (image.width() as usize, image.height() as usize);
    let frame = Frame::new(&image, w, h, w * 4, PixelFormat::Rgba).unwrap();
    let text = reader.read(&frame.crop(34, 3, 580, 28)).unwrap();
    assert_eq!(text.text, "Rechargeable battery");
    assert!(text.confidence > 0.8, "{text:?}");
}
