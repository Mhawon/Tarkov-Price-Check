//! Chaîne complète sur de vraies captures, gardées en local dans `captures/` (hors git).
//! `cargo test --release -p tpc-vision --test captures -- --ignored --nocapture`

use std::time::Instant;

use image::imageops::{FilterType, resize};
use tpc_core::{Client, GameMode, Lang, MatchOutcome, Matcher, Store, load};
use tpc_vision::*;

const EXPECTED: [(&str, Lang, &[&str]); 11] = [
    (
        "chiffre+piege",
        Lang::Fr,
        &["Boite de munitions 5,56 x 45 mm M855 (100 cartouches)"],
    ),
    ("chiffre2", Lang::Fr, &["Injecteur d'antidote xTG-12"]),
    ("coin", Lang::Fr, &["Multiprise triplite"]),
    ("court1", Lang::Fr, &["Pince ronde"]),
    ("court2", Lang::Fr, &["Balise MS2000"]),
    (
        "double",
        Lang::Fr,
        &["9 x 18 mm PM PPT gzh", "Briquet Crickent"],
    ),
    ("eng", Lang::En, &["Flat screwdriver (Long)"]),
    (
        "long1",
        Lang::Fr,
        &["Fusil d'assaut Kalashnikov AKS-74UN 5,45 x 39 mm"],
    ),
    (
        "long2",
        Lang::Fr,
        &["Clé de la chambre 218 aile ouest de la station thermale"],
    ),
    ("res-differente", Lang::En, &["Insulating tape"]),
    ("sans-rien", Lang::Fr, &[]),
];

fn check(scales: &[f32]) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let reader = Reader::from_files(
        format!("{root}/assets/models/ppocrv6_small_rec.onnx"),
        format!("{root}/assets/models/ppocrv6_small_rec.txt"),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let [fr, en] = [Lang::Fr, Lang::En].map(|lang| {
        let catalog = load(
            &Client::default(),
            &Store::new(dir.path()),
            GameMode::Regular,
            lang,
        )
        .unwrap()
        .catalog;
        (Matcher::new(&catalog), catalog)
    });
    let mut errors = Vec::new();
    for (name, lang, expected) in EXPECTED {
        let original = image::open(format!("{root}/captures/{name}.png"))
            .unwrap()
            .to_rgba8();
        let (matcher, catalog) = if lang == Lang::Fr { &fr } else { &en };
        for &scale in scales {
            let image = if scale == 1.0 {
                original.clone()
            } else {
                let size = |v: u32| (v as f32 * scale) as u32;
                resize(
                    &original,
                    size(original.width()),
                    size(original.height()),
                    FilterType::Triangle,
                )
            };
            let (w, h) = (image.width() as usize, image.height() as usize);
            let frame = Frame::new(&image, w, h, w * 4, PixelFormat::Rgba).unwrap();
            let start = Instant::now();
            let bars = find_title_bars(&frame);
            let detection = start.elapsed();
            let start = Instant::now();
            let texts: Vec<_> = bars
                .iter()
                .map(|b| reader.read(&b.title).unwrap())
                .collect();
            let ocr = start.elapsed();
            let names: Vec<_> = texts
                .iter()
                .map(|t| match matcher.find(&t.text) {
                    MatchOutcome::Unique { index, .. } => catalog.items[index].name.clone(),
                    other => format!("{other:?} pour {:?}", t.text),
                })
                .collect();
            println!("{name} {w}x{h} : détection {detection:.1?}, OCR {ocr:.1?}, {texts:?}");
            if names != expected {
                errors.push(format!("{name} {w}x{h} : {names:?}"));
            }
        }
    }
    assert!(errors.is_empty(), "{errors:#?}");
}

#[test]
#[ignore]
fn native_size() {
    check(&[1.0]);
}

#[test]
#[ignore]
fn simulated_sizes() {
    check(&[0.5, 0.67, 0.75, 0.9, 1.25, 1.5]);
}
