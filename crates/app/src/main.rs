#![cfg_attr(windows, windows_subsystem = "windows")]

mod capture;
mod engine;
mod hotkey;
mod overlay;
mod settings;
mod text;
mod ui;

use std::sync::mpsc;

use eframe::egui;
use tpc_vision::{OcrError, Reader};

use engine::{Engine, SharedView};
use settings::Settings;

/// Icônes d'objets intégrées à l'exécutable ; vide hors des versions publiées (voir `build.rs`).
static ICON_PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icons.pack"));

/// Modèle OCR intégré à l'exécutable.
fn reader() -> Result<Reader, OcrError> {
    Reader::new(
        include_bytes!("../../../assets/models/ppocrv6_small_rec.onnx").to_vec(),
        include_str!("../../../assets/models/ppocrv6_small_rec.txt"),
    )
}

fn main() -> eframe::Result {
    let dir = settings::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    // Une seule instance : le verrou est libéré à la fermeture, même après un plantage.
    let lock = std::fs::File::create(dir.join("instance.lock"));
    if let Ok(file) = &lock
        && matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock))
    {
        return Ok(());
    }

    let settings = Settings::load(&dir);
    let icon = image::load_from_memory(include_bytes!("../../../assets/icon.png"))
        .map(|i| i.to_rgba8())
        .map(|i| egui::IconData {
            width: i.width(),
            height: i.height(),
            rgba: i.into_raw(),
        })
        .unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tarkov Price Check")
            .with_inner_size([400.0, 260.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Tarkov Price Check",
        options,
        Box::new(move |cc| {
            let (sender, receiver) = mpsc::channel();
            let view = SharedView::default();
            let reader = reader()?;
            let ctx = cc.egui_ctx.clone();
            let (thread_view, thread_sender) = (view.clone(), sender.clone());
            let (thread_settings, cache) = (settings.clone(), dir.join("cache"));
            let icon_dir = cache.join("icons");
            std::thread::spawn(move || {
                let pack = tpc_core::IconPack::new(ICON_PACK);
                let engine = Engine::new(thread_settings, capture::open(), reader)
                    .with_icons(pack, Some(icon_dir));
                engine::run(engine, receiver, thread_sender, cache, thread_view, || {
                    ctx.request_repaint_of(overlay::id());
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                });
            });
            Ok(Box::new(ui::App::new(
                &cc.egui_ctx,
                settings,
                dir,
                view,
                sender,
            )))
        }),
    )
}
