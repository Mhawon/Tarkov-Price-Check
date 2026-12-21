//! Petite fenêtre toujours visible qui affiche les prix.

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, TextureHandle,
    Vec2, ViewportCommand, ViewportId,
};
use tpc_core::{GameMode, Item, Lang};

use crate::engine::{Command, Content, SharedView};
use crate::text::{currency, number, tr, trader_name};

const WIDTH: f32 = 330.0;
const GREEN: Color32 = Color32::from_rgb(95, 220, 95);
const YELLOW: Color32 = Color32::from_rgb(240, 220, 80);
const GREY: Color32 = Color32::from_rgb(150, 150, 150);

pub fn id() -> ViewportId {
    ViewportId::from_hash_of("overlay")
}

/// État partagé entre la fenêtre principale et l'overlay.
#[derive(Clone)]
pub struct Overlay {
    pub view: SharedView,
    pub commands: Sender<Command>,
    pub portraits: Arc<HashMap<&'static str, TextureHandle>>,
    /// Dernière position connue, à enregistrer.
    pub position: Arc<Mutex<Option<[f32; 2]>>>,
}

impl Overlay {
    pub fn show(&self, ctx: &egui::Context, start: [f32; 2], locked: bool, lang: Lang) {
        let builder = egui::ViewportBuilder::default()
            .with_title("Tarkov Price Check - overlay")
            .with_position(start)
            .with_inner_size([1.0, 1.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_has_shadow(false)
            .with_always_on_top();
        let this = self.clone();
        ctx.show_viewport_deferred(id(), builder, move |ui, _| this.ui(ui, locked, lang));
    }

    fn ui(&self, ui: &mut egui::Ui, locked: bool, lang: Lang) {
        let (content, mode) = {
            let view = self.view.lock();
            (view.content.clone(), view.mode)
        };
        ui.ctx()
            .send_viewport_cmd_if_changed("passthrough", locked, |v| {
                ViewportCommand::MousePassthrough(v)
            });
        if content == Content::Hidden {
            // Réduite à un point plutôt que masquée : une fenêtre masquée n'est plus redessinée.
            ui.ctx().send_viewport_cmd_if_changed(
                "size",
                Vec2::splat(1.0),
                ViewportCommand::InnerSize,
            );
            return;
        }

        // Avant le contenu, pour que le bouton de fermeture reste au-dessus.
        if !locked {
            let drag = ui.interact(ui.max_rect(), ui.scope_id().with("drag"), Sense::drag());
            if drag.drag_started() {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
        }

        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(WIDTH, 1000.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        let card = egui::Frame::new()
            .fill(Color32::from_rgb(18, 19, 19))
            .stroke(Stroke::new(1.0, Color32::from_gray(75)))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(10, 7))
            .show(&mut child, |ui| {
                ui.set_width(WIDTH - 22.0);
                self.card(ui, &content, mode, locked, lang);
            });
        let size = card.response.rect.size().ceil();
        ui.ctx()
            .send_viewport_cmd_if_changed("size", size, ViewportCommand::InnerSize);

        if let Some(rect) = ui.ctx().input(|i| i.viewport().outer_rect) {
            *self.position.lock().unwrap_or_else(PoisonError::into_inner) =
                Some([rect.min.x, rect.min.y]);
        }
    }

    fn card(
        &self,
        ui: &mut egui::Ui,
        content: &Content,
        mode: Option<GameMode>,
        locked: bool,
        lang: Lang,
    ) {
        let title = match content {
            Content::Item(item) => item.name.clone(),
            Content::Choices(_) => {
                tr(lang, "Plusieurs objets possibles", "Several possible items").to_owned()
            }
            Content::NoWindow => {
                tr(lang, "Aucune fenêtre d'inspection", "No inspection window").to_owned()
            }
            Content::Unknown(text) => {
                format!(
                    "{} « {text} »",
                    tr(lang, "Objet non reconnu :", "Unknown item:")
                )
            }
            Content::Loading => tr(lang, "Chargement des prix…", "Loading prices…").to_owned(),
            Content::Hidden => String::new(),
        };
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            if !locked
                && ui
                    .add(egui::Button::new(RichText::new("✕").color(GREY)).frame(false))
                    .clicked()
            {
                let _ = self.commands.send(Command::Dismiss);
            }
            if let Some(mode) = mode {
                ui.label(RichText::new(mode_name(mode)).small().color(GREY));
            }
            ui.with_layout(Layout::left_to_right(Align::TOP), |ui| {
                ui.add(
                    egui::Label::new(RichText::new(title).strong().color(Color32::WHITE)).wrap(),
                );
            });
        });

        match content {
            Content::Item(item) => self.item(ui, item, lang),
            Content::Choices(items) => {
                for item in items {
                    ui.add_space(3.0);
                    let same_name = items.iter().filter(|i| i.name == item.name).count() > 1;
                    choice(ui, item, same_name, lang);
                }
            }
            _ => {}
        }
    }

    fn item(&self, ui: &mut egui::Ui, item: &Item, lang: Lang) {
        ui.add_space(4.0);
        ui.columns(2, |columns| {
            let trader = item.best_trader.as_ref();
            self.price(
                &mut columns[0],
                trader.map_or("", |t| t.trader.as_str()),
                &trader.map_or_else(
                    || tr(lang, "Aucun marchand", "No trader").to_owned(),
                    |t| trader_name(&t.trader),
                ),
                trader.map(|t| format!("{} {}", number(t.price), currency(&t.currency))),
                GREEN,
            );
            let flea = item.flea.as_ref().and_then(|f| f.last_low.or(f.avg_24h));
            let label = if item.no_flea {
                tr(lang, "Marché interdit", "Flea banned")
            } else {
                tr(lang, "Marché", "Flea market")
            };
            self.price(
                &mut columns[1],
                "flea",
                label,
                flea.map(|p| format!("{} ₽", number(p))),
                YELLOW,
            );
        });

        let mut details = Vec::new();
        if item.slots > 1
            && let Some(price) = item.price_per_slot()
        {
            details.push(format!(
                "{} ₽ / {}",
                number(price),
                tr(lang, "case", "slot")
            ));
        }
        if let Some(average) = item.flea.as_ref().and_then(|f| f.avg_24h) {
            details.push(format!(
                "{} {} ₽",
                tr(lang, "moy. 24 h :", "24h avg:"),
                number(average)
            ));
        }
        if !details.is_empty() {
            ui.add_space(3.0);
            ui.label(RichText::new(details.join("   ·   ")).small().color(GREY));
        }
    }

    fn price(
        &self,
        ui: &mut egui::Ui,
        portrait: &str,
        label: &str,
        price: Option<String>,
        color: Color32,
    ) {
        ui.horizontal(|ui| {
            if let Some(texture) = self.portraits.get(portrait) {
                ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(34.0)));
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(label).small().color(Color32::LIGHT_GRAY));
                let price = price.unwrap_or_else(|| "-".to_owned());
                ui.label(RichText::new(price).strong().size(14.5).color(color));
            });
        });
    }
}

fn choice(ui: &mut egui::Ui, item: &Item, same_name: bool, lang: Lang) {
    let name = if same_name {
        format!("{} ({})", item.name, item.normalized_name.replace('-', " "))
    } else {
        item.name.clone()
    };
    ui.add(egui::Label::new(RichText::new(name).color(Color32::LIGHT_GRAY)).truncate());
    ui.horizontal(|ui| {
        let trader = item.best_trader.as_ref().map_or_else(
            || "-".to_owned(),
            |t| {
                let price = format!("{} {}", number(t.price), currency(&t.currency));
                format!("{} {price}", trader_name(&t.trader))
            },
        );
        ui.label(RichText::new(trader).small().color(GREEN));
        let flea = item.flea.as_ref().and_then(|f| f.last_low.or(f.avg_24h));
        let flea = flea.map_or_else(|| "-".to_owned(), |p| format!("{} ₽", number(p)));
        let label = tr(lang, "Marché", "Flea");
        ui.label(
            RichText::new(format!("{label} {flea}"))
                .small()
                .color(YELLOW),
        );
    });
}

pub fn mode_name(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Regular => "PvP",
        GameMode::Pve => "PvE",
    }
}

/// Évite de renvoyer la même commande à chaque image, ce qui bouclerait sans fin.
trait SendIfChanged {
    fn send_viewport_cmd_if_changed<T: Clone + PartialEq + Send + Sync + 'static>(
        &self,
        key: &'static str,
        value: T,
        command: impl FnOnce(T) -> ViewportCommand,
    );
}

impl SendIfChanged for egui::Context {
    fn send_viewport_cmd_if_changed<T: Clone + PartialEq + Send + Sync + 'static>(
        &self,
        key: &'static str,
        value: T,
        command: impl FnOnce(T) -> ViewportCommand,
    ) {
        let id = egui::Id::unique(("overlay", key));
        if self.data(|d| d.get_temp::<T>(id)).as_ref() != Some(&value) {
            self.data_mut(|d| d.insert_temp(id, value.clone()));
            self.send_viewport_cmd(command(value));
        }
    }
}
