//! Capture de l'écran choisi. On ne cherche ni la fenêtre ni le processus du jeu.

use tpc_vision::PixelFormat;

pub struct Capture {
    pub data: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub format: PixelFormat,
}

pub trait Screen {
    fn capture(&mut self, monitor: Option<&str>) -> Result<Capture, String>;
}

fn from_image(image: image::RgbaImage) -> Capture {
    Capture {
        width: image.width() as usize,
        height: image.height() as usize,
        data: image.into_raw(),
        format: PixelFormat::Rgba,
    }
}

/// Lit une image sur disque à la place de l'écran (`TPC_CAPTURE`), pour le développement.
struct FileScreen(std::path::PathBuf);

impl Screen for FileScreen {
    fn capture(&mut self, _: Option<&str>) -> Result<Capture, String> {
        image::open(&self.0)
            .map(|i| from_image(i.to_rgba8()))
            .map_err(|e| e.to_string())
    }
}

pub fn open() -> Box<dyn Screen> {
    match std::env::var_os("TPC_CAPTURE") {
        Some(path) => Box::new(FileScreen(path.into())),
        None => Box::new(system::SystemScreen),
    }
}

pub use system::monitors;

#[cfg(windows)]
mod system {
    use super::{Capture, Screen, from_image};
    use xcap::Monitor;

    pub struct SystemScreen;

    /// Écrans disponibles : nom système et libellé.
    pub fn monitors() -> Vec<(String, String)> {
        Monitor::all()
            .unwrap_or_default()
            .iter()
            .filter_map(|m| {
                let name = m.name().ok()?;
                let label = m.friendly_name().unwrap_or_else(|_| name.clone());
                let size = format!("{} x {}", m.width().ok()?, m.height().ok()?);
                Some((name, format!("{label} ({size})")))
            })
            .collect()
    }

    impl Screen for SystemScreen {
        fn capture(&mut self, wanted: Option<&str>) -> Result<Capture, String> {
            let monitors = Monitor::all().map_err(|e| e.to_string())?;
            let monitor = monitors
                .iter()
                .find(|m| wanted.is_some() && m.name().ok().as_deref() == wanted)
                .or_else(|| monitors.iter().find(|m| m.is_primary().unwrap_or(false)))
                .or(monitors.first())
                .ok_or("aucun écran trouvé")?;
            monitor
                .capture_image()
                .map(from_image)
                .map_err(|e| e.to_string())
        }
    }
}

#[cfg(not(windows))]
mod system {
    use super::{Capture, Screen};

    pub struct SystemScreen;

    pub fn monitors() -> Vec<(String, String)> {
        Vec::new()
    }

    impl Screen for SystemScreen {
        fn capture(&mut self, _: Option<&str>) -> Result<Capture, String> {
            Err("capture disponible seulement sous Windows (voir TPC_CAPTURE)".to_owned())
        }
    }
}
