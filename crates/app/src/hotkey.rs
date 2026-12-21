//! Raccourci clavier global.

#[cfg(windows)]
pub struct Hotkey {
    manager: Option<global_hotkey::GlobalHotKeyManager>,
    current: Option<global_hotkey::hotkey::HotKey>,
}

#[cfg(windows)]
impl Hotkey {
    /// À créer sur le fil de l'interface.
    pub fn new(on_press: impl Fn() + Send + Sync + 'static) -> Self {
        use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state() == HotKeyState::Pressed {
                on_press();
            }
        }));
        Self {
            manager: GlobalHotKeyManager::new().ok(),
            current: None,
        }
    }

    /// Remplace le raccourci ; l'ancien reste actif en cas d'échec.
    pub fn set(&mut self, name: &str) -> Result<(), String> {
        let manager = self.manager.as_ref().ok_or("raccourcis indisponibles")?;
        let next: global_hotkey::hotkey::HotKey = name
            .parse()
            .map_err(|_| format!("touche non prise en charge : {name}"))?;
        if self.current == Some(next) {
            return Ok(());
        }
        manager.register(next).map_err(|e| e.to_string())?;
        if let Some(old) = self.current.replace(next) {
            let _ = manager.unregister(old);
        }
        Ok(())
    }
}

#[cfg(not(windows))]
pub struct Hotkey;

#[cfg(not(windows))]
impl Hotkey {
    pub fn new(_: impl Fn() + Send + Sync + 'static) -> Self {
        Self
    }

    pub fn set(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
}
