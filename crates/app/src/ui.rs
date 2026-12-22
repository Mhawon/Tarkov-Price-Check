//! Fenêtre principale.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Color32, RichText, Vec2};
use tpc_core::{GameMode, Lang};

use crate::capture;
use crate::engine::{Command, SharedView};
use crate::hotkey::Hotkey;
use crate::overlay::{Overlay, mode_name};
use crate::settings::Settings;
use crate::text::{number, tr};

const PORTRAITS: [(&str, &[u8]); 11] = [
    (
        "fence",
        include_bytes!("../../../assets/traders/Fence_Portrait.webp"),
    ),
    (
        "flea",
        include_bytes!("../../../assets/traders/Flea_Portrait.webp"),
    ),
    (
        "jaeger",
        include_bytes!("../../../assets/traders/Jaeger_Portrait.webp"),
    ),
    (
        "lightkeeper",
        include_bytes!("../../../assets/traders/Lightkeeper_Portrait.webp"),
    ),
    (
        "mechanic",
        include_bytes!("../../../assets/traders/Mechanic_Portrait.webp"),
    ),
    (
        "peacekeeper",
        include_bytes!("../../../assets/traders/Peacekeeper_Portrait.webp"),
    ),
    (
        "prapor",
        include_bytes!("../../../assets/traders/Prapor_Portrait.webp"),
    ),
    (
        "ragman",
        include_bytes!("../../../assets/traders/Ragman_Portrait.webp"),
    ),
    (
        "ref",
        include_bytes!("../../../assets/traders/Ref_Portrait.webp"),
    ),
    (
        "skier",
        include_bytes!("../../../assets/traders/Skier_Portrait.webp"),
    ),
    (
        "therapist",
        include_bytes!("../../../assets/traders/Therapist_Portrait.webp"),
    ),
];

/// La police d'egui n'a ni « ₽ » ni « ✕ » : extrait de DejaVu Sans, en repli.
fn add_symbols(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let symbols = egui::FontData::from_static(include_bytes!("../../../assets/fonts/symbols.ttf"));
    fonts
        .font_data
        .insert("symbols".to_owned(), Arc::new(symbols));
    for family in fonts.families.values_mut() {
        family.push("symbols".to_owned());
    }
    ctx.set_fonts(fonts);
}

pub struct App {
    settings: Settings,
    dir: PathBuf,
    view: SharedView,
    commands: Sender<Command>,
    overlay: Overlay,
    overlay_start: [f32; 2],
    hotkey: Hotkey,
    hotkey_error: Option<String>,
    listening: bool,
    monitors: Vec<(String, String)>,
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        settings: Settings,
        dir: PathBuf,
        view: SharedView,
        commands: Sender<Command>,
    ) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        add_symbols(ctx);
        let portraits = PORTRAITS
            .iter()
            .filter_map(|(name, bytes)| {
                let image = image::load_from_memory(bytes).ok()?.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image);
                Some((
                    *name,
                    ctx.load_texture(*name, pixels, egui::TextureOptions::LINEAR),
                ))
            })
            .collect::<HashMap<_, _>>();
        let on_press = commands.clone();
        let mut hotkey = Hotkey::new(move || {
            let _ = on_press.send(Command::Scan);
        });
        Self {
            hotkey_error: hotkey.set(&settings.hotkey).err(),
            hotkey,
            overlay: Overlay {
                view: view.clone(),
                commands: commands.clone(),
                portraits: Arc::new(portraits),
                icons: Arc::default(),
                position: Arc::new(Mutex::new(None)),
            },
            overlay_start: settings.overlay_position,
            settings,
            dir,
            view,
            commands,
            listening: false,
            monitors: capture::monitors(),
        }
    }

    fn save(&mut self) {
        let position = self.overlay.position.lock();
        if let Some(position) = *position.unwrap_or_else(PoisonError::into_inner) {
            self.settings.overlay_position = position;
        }
        let _ = self.settings.save(&self.dir);
    }

    fn listen(&mut self, ctx: &egui::Context) {
        let pressed = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            })
        });
        if let Some(key) = pressed {
            self.listening = false;
            if key != egui::Key::Escape {
                let name = key.name().to_uppercase();
                self.hotkey_error = self.hotkey.set(&name).err();
                if self.hotkey_error.is_none() {
                    self.settings.hotkey = name;
                }
            }
        }
    }

    fn mode_picker(&mut self, ui: &mut egui::Ui) {
        let lang = self.settings.lang;
        if self.settings.mode.is_none() {
            let text = tr(
                lang,
                "Choisis ton mode de jeu : les prix sont différents.",
                "Pick your game mode: prices are different.",
            );
            ui.label(RichText::new(text).color(Color32::YELLOW));
        }
        ui.columns(2, |columns| {
            for (ui, mode) in columns.iter_mut().zip([GameMode::Regular, GameMode::Pve]) {
                let selected = self.settings.mode == Some(mode);
                let label = RichText::new(mode_name(mode)).size(18.0).strong();
                let button = egui::Button::new(label)
                    .selected(selected)
                    .min_size(Vec2::new(ui.available_width(), 36.0));
                if ui.add(button).clicked() {
                    self.settings.mode = Some(mode);
                }
            }
        });
    }

    fn options(&mut self, ui: &mut egui::Ui) {
        let lang = self.settings.lang;
        let s = &mut self.settings;
        ui.checkbox(
            &mut s.auto_scan,
            tr(lang, "Auto-scan (affiche les prix tout seul)", "Auto-scan"),
        );
        ui.checkbox(
            &mut s.overlay_locked,
            tr(
                lang,
                "Verrouiller l'overlay (laisse passer les clics)",
                "Lock overlay (click-through)",
            ),
        );
        ui.add_space(6.0);
        egui::Grid::new("options")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.label(tr(lang, "Scan manuel", "Manual scan"));
                let label = if self.listening {
                    tr(lang, "Appuie sur une touche…", "Press a key…").to_owned()
                } else {
                    s.hotkey.clone()
                };
                if ui.button(label).clicked() {
                    self.listening = !self.listening;
                }
                ui.end_row();

                ui.label(tr(lang, "Langue du jeu", "Game language"));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.lang, Lang::Fr, "Français");
                    ui.selectable_value(&mut s.lang, Lang::En, "English");
                });
                ui.end_row();

                ui.label(tr(lang, "Vitesse", "Speed"));
                ui.horizontal(|ui| {
                    for (label, ms) in [
                        (tr(lang, "Rapide", "Fast"), 250),
                        (tr(lang, "Normale", "Normal"), 500),
                        (tr(lang, "Lente", "Slow"), 1000),
                    ] {
                        ui.selectable_value(&mut s.interval_ms, ms, label);
                    }
                });
                ui.end_row();

                if self.monitors.len() > 1 {
                    ui.label(tr(lang, "Écran du jeu", "Game screen"));
                    let primary = tr(lang, "Écran principal", "Primary screen");
                    let current = self
                        .monitors
                        .iter()
                        .find(|m| Some(&m.0) == s.monitor.as_ref())
                        .map_or(primary, |m| m.1.as_str());
                    egui::ComboBox::from_id_salt("monitor")
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut s.monitor, None, primary);
                            for (name, label) in &self.monitors {
                                ui.selectable_value(&mut s.monitor, Some(name.clone()), label);
                            }
                        });
                    ui.end_row();
                }
            });
        if let Some(error) = &self.hotkey_error {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
    }

    fn status(&self, ui: &mut egui::Ui) {
        let lang = self.settings.lang;
        let view = self.view.lock().clone();
        match (&view.data, view.mode) {
            (_, None) => {}
            (None, _) if view.error.is_none() => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr(lang, "Chargement des prix…", "Loading prices…"));
                });
            }
            (None, _) => {}
            (Some(data), Some(mode)) => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let minutes = now.saturating_sub(data.fetched_at) / 60;
                let age = tr(lang, "vérifiés il y a", "checked");
                let text = format!(
                    "{} {} · {} {} · {age} {minutes} min{}",
                    tr(lang, "Prix", "Prices"),
                    mode_name(mode),
                    number(data.items as i64),
                    tr(lang, "objets", "items"),
                    tr(lang, "", " ago"),
                );
                let color = if data.stale {
                    Color32::ORANGE
                } else {
                    Color32::LIGHT_GREEN
                };
                ui.label(RichText::new(text).small().color(color));
            }
        }
        if let Some(error) = &view.error {
            ui.label(RichText::new(error).small().color(Color32::ORANGE));
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.overlay.reveal(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let before = self.settings.clone();
        if self.listening {
            self.listen(&ctx);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            self.mode_picker(ui);
            ui.add_space(8.0);
            self.options(ui);
            ui.add_space(8.0);
            ui.separator();
            self.status(ui);
        });
        if self.settings != before {
            let settings = Box::new(self.settings.clone());
            let _ = self.commands.send(Command::Configure(settings));
            self.save();
        }
        self.overlay.show(
            &ctx,
            self.overlay_start,
            self.settings.overlay_locked,
            self.settings.lang,
        );
        ctx.request_repaint_after(Duration::from_secs(30));
    }

    /// Fond transparent, pour l'overlay ; la fenêtre principale peint le sien.
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save();
    }
}
