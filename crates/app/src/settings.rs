//! Réglages de l'utilisateur, enregistrés en JSON.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tpc_core::{GameMode, Lang};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// `None` tant que l'utilisateur n'a pas choisi : les prix PvP et PvE sont très différents.
    pub mode: Option<GameMode>,
    pub lang: Lang,
    pub hotkey: String,
    pub auto_scan: bool,
    pub interval_ms: u64,
    /// Nom de l'écran à lire ; `None` pour l'écran principal.
    pub monitor: Option<String>,
    pub overlay_position: [f32; 2],
    /// L'overlay laisse passer les clics et ne peut plus être déplacé.
    pub overlay_locked: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: None,
            lang: Lang::Fr,
            hotkey: "F2".to_owned(),
            auto_scan: true,
            interval_ms: 500,
            monitor: None,
            overlay_position: [50.0, 50.0],
            overlay_locked: false,
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        std::fs::read(dir.join("settings.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let temp = dir.join("settings.json.tmp");
        std::fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(temp, dir.join("settings.json"))
    }
}

/// Dossier des réglages et du cache.
pub fn data_dir() -> PathBuf {
    let var = |name| std::env::var_os(name).map(PathBuf::from);
    var("TPC_DIR")
        .or_else(|| var("LOCALAPPDATA").map(|d| d.join("TarkovPriceCheck")))
        .or_else(|| var("HOME").map(|d| d.join(".local/share/tarkov-price-check")))
        .unwrap_or_else(|| PathBuf::from("."))
}
