//! Fil de travail : capture, détection, OCR, recherche. L'interface ne fait qu'afficher `View`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui::ColorImage;
use tpc_core::{
    Catalog, Client, GameMode, IconPack, Item, Lang, Loaded, MatchOutcome, Matcher, PriceRange,
    Store, history, load, load_cached,
};
use tpc_vision::{Frame, Reader, TitleImage, find_title_bars};

use crate::capture::Screen;
use crate::settings::Settings;

const REFRESH: Duration = Duration::from_secs(15 * 60);
const RETRY: Duration = Duration::from_secs(60);
/// Durée d'affichage après un scan manuel, quand l'auto-scan est coupé.
const MANUAL_DISPLAY: Duration = Duration::from_secs(12);
const MESSAGE_DISPLAY: Duration = Duration::from_secs(3);
/// Durée de validité d'un historique de prix (un relevé toutes les deux heures environ).
const HISTORY_TTL: Duration = Duration::from_secs(30 * 60);
const HISTORY_RETRY: Duration = Duration::from_secs(2 * 60);
const ASSETS: &str = "https://assets.tarkov.dev/";

pub enum Command {
    Scan,
    Dismiss,
    /// Garde l'objet affiché même quand sa fenêtre se ferme.
    Pin(bool),
    Configure(Box<Settings>),
    Data(Box<Data>),
    DataError(GameMode, Lang, String),
    /// Icône téléchargée (`None` en cas d'échec).
    Icon(String, Option<Vec<u8>>),
    History(GameMode, String, Option<Vec<PriceRange>>),
}

/// Moment de la demande ou de la réponse, et min/max reçus (`None` : en attente ou échec).
type HistoryEntry = (Instant, Option<Vec<PriceRange>>);

/// Téléchargement à lancer par la boucle, hors du fil de travail.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Icon {
        id: String,
        path: String,
    },
    History {
        mode: GameMode,
        id: String,
        current: Option<i64>,
    },
}

/// Catalogue prêt à l'emploi.
pub struct Data {
    pub mode: GameMode,
    pub lang: Lang,
    pub loaded: Loaded,
    pub matcher: Matcher,
}

impl Data {
    pub fn new(mode: GameMode, lang: Lang, loaded: Loaded) -> Self {
        let matcher = Matcher::new(&loaded.catalog);
        Self {
            mode,
            lang,
            loaded,
            matcher,
        }
    }

    fn catalog(&self) -> &Catalog {
        &self.loaded.catalog
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Content {
    #[default]
    Hidden,
    Item(Box<Item>),
    /// Plusieurs objets possibles.
    Choices(Vec<Item>),
    NoWindow,
    Unknown(String),
    Loading,
}

#[derive(Debug, Clone, Default)]
pub struct DataInfo {
    pub items: usize,
    pub stale: bool,
    pub fetched_at: u64,
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub content: Content,
    pub mode: Option<GameMode>,
    pub pinned: bool,
    /// Icônes des objets affichés.
    pub icons: HashMap<String, Arc<ColorImage>>,
    /// Min et max du marché pour l'objet affiché, une fois l'historique reçu.
    pub ranges: Vec<PriceRange>,
    pub data: Option<DataInfo>,
    pub error: Option<String>,
}

#[derive(Clone, Default)]
pub struct SharedView(Arc<Mutex<View>>);

impl SharedView {
    pub fn lock(&self) -> MutexGuard<'_, View> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Engine {
    settings: Settings,
    screen: Box<dyn Screen>,
    reader: Reader,
    data: Option<Data>,
    titles: Vec<TitleImage>,
    content: Content,
    hide_at: Option<Instant>,
    pinned: bool,
    error: Option<String>,
    pack: IconPack<'static>,
    /// Dossier où garder les icônes absentes du pack.
    icon_dir: Option<PathBuf>,
    /// `None` : en cours de téléchargement ou introuvable.
    icons: HashMap<String, Option<Arc<ColorImage>>>,
    history: HashMap<(GameMode, String), HistoryEntry>,
    requests: Vec<Request>,
}

impl Engine {
    pub fn new(settings: Settings, screen: Box<dyn Screen>, reader: Reader) -> Self {
        Self {
            settings,
            screen,
            reader,
            data: None,
            titles: Vec::new(),
            content: Content::Hidden,
            hide_at: None,
            pinned: false,
            error: None,
            pack: IconPack::default(),
            icon_dir: None,
            icons: HashMap::new(),
            history: HashMap::new(),
            requests: Vec::new(),
        }
    }

    pub fn with_icons(mut self, pack: IconPack<'static>, dir: Option<PathBuf>) -> Self {
        self.pack = pack;
        self.icon_dir = dir;
        self
    }

    fn shown(&self) -> Vec<&Item> {
        match &self.content {
            Content::Item(item) => vec![item],
            Content::Choices(items) => items.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// Prépare l'icône et l'historique des objets qui viennent d'être affichés.
    fn prepare(&mut self) {
        let shown: Vec<Item> = self.shown().into_iter().cloned().collect();
        for item in &shown {
            if self.icons.contains_key(&item.id) {
                continue;
            }
            let image = self.local_icon(&item.id);
            if image.is_none()
                && let Some(path) = item
                    .icon_link
                    .as_deref()
                    .and_then(|l| l.strip_prefix(ASSETS))
            {
                self.requests.push(Request::Icon {
                    id: item.id.clone(),
                    path: path.to_owned(),
                });
            }
            self.icons.insert(item.id.clone(), image);
        }
        if let ([item], Some(mode)) = (shown.as_slice(), self.settings.mode) {
            let key = (mode, item.id.clone());
            let fresh = self.history.get(&key).is_some_and(|(at, ranges)| {
                let ttl = if ranges.is_some() {
                    HISTORY_TTL
                } else {
                    HISTORY_RETRY
                };
                at.elapsed() < ttl
            });
            if !fresh && item.flea.is_some() {
                // Marqué tout de suite pour ne pas relancer la même requête à chaque scan.
                self.history.insert(key, (Instant::now(), None));
                self.requests.push(Request::History {
                    mode,
                    id: item.id.clone(),
                    current: item.flea.as_ref().and_then(|f| f.last_low),
                });
            }
        }
    }

    fn local_icon(&self, id: &str) -> Option<Arc<ColorImage>> {
        if let Some(image) = self.pack.get(id).and_then(decode) {
            return Some(image);
        }
        let file = self.icon_dir.as_ref()?.join(format!("{id}.webp"));
        decode(&std::fs::read(file).ok()?)
    }

    pub fn set_icon(&mut self, id: String, bytes: Option<Vec<u8>>) {
        let image = bytes.as_deref().and_then(decode);
        if let (Some(bytes), Some(_), Some(dir)) = (&bytes, &image, &self.icon_dir)
            && id.chars().all(|c| c.is_ascii_alphanumeric())
        {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join(format!("{id}.webp")), bytes);
        }
        self.icons.insert(id, image);
    }

    pub fn set_history(&mut self, mode: GameMode, id: String, ranges: Option<Vec<PriceRange>>) {
        self.history.insert((mode, id), (Instant::now(), ranges));
    }

    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    pub fn view(&self) -> View {
        let icons = self
            .shown()
            .iter()
            .filter_map(|i| Some((i.id.clone(), self.icons.get(&i.id)?.clone()?)))
            .collect();
        let ranges = match (&self.content, self.settings.mode) {
            (Content::Item(item), Some(mode)) => self
                .history
                .get(&(mode, item.id.clone()))
                .and_then(|(_, r)| r.clone())
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        View {
            content: self.content.clone(),
            mode: self.settings.mode,
            pinned: self.pinned,
            icons,
            ranges,
            data: self.data.as_ref().map(|d| DataInfo {
                items: d.catalog().items.len(),
                stale: d.loaded.stale,
                fetched_at: d.loaded.fetched_at,
            }),
            error: self.error.clone(),
        }
    }

    pub fn configure(&mut self, settings: Settings) {
        // Ne jamais laisser à l'écran un prix de l'autre mode.
        if (settings.mode, settings.lang) != (self.settings.mode, self.settings.lang) {
            self.data = None;
            self.error = None;
            self.hide();
        }
        if settings.auto_scan != self.settings.auto_scan {
            self.hide();
        }
        self.settings = settings;
    }

    pub fn set_data(&mut self, data: Data) {
        if Some(data.mode) == self.settings.mode && data.lang == self.settings.lang {
            self.error = data.loaded.warning.clone();
            self.data = Some(data);
            // Réaffiche l'objet en cours avec les nouveaux prix.
            self.titles.clear();
        }
    }

    pub fn dismiss(&mut self) {
        self.content = Content::Hidden;
        self.hide_at = None;
        self.pinned = false;
    }

    /// N'épingle que des prix : un message n'a pas à rester.
    pub fn pin(&mut self, pinned: bool) {
        self.pinned = pinned && matches!(self.content, Content::Item(_) | Content::Choices(_));
        if self.pinned {
            self.hide_at = None;
        }
    }

    fn hide(&mut self) {
        self.dismiss();
        self.titles.clear();
    }

    /// Efface ce qui est arrivé au bout de sa durée d'affichage.
    pub fn expire(&mut self, now: Instant) {
        if self.hide_at.is_some_and(|at| now >= at) {
            self.dismiss();
        }
    }

    fn show(&mut self, content: Content, duration: Option<Duration>) {
        let message = !matches!(content, Content::Item(_) | Content::Choices(_));
        if self.pinned && message {
            // Épinglé : un message ne remplace pas le prix.
            return;
        }
        self.content = content;
        self.hide_at = (!self.pinned)
            .then(|| duration.map(|d| Instant::now() + d))
            .flatten();
        self.prepare();
    }

    /// Fenêtre fermée ou titre illisible : cache l'overlay, sauf s'il est épinglé.
    fn lost(&mut self) {
        if !self.pinned {
            self.dismiss();
        }
    }

    pub fn scan(&mut self, manual: bool) {
        if self.data.is_none() {
            if manual && self.settings.mode.is_some() {
                self.show(Content::Loading, Some(MESSAGE_DISPLAY));
            }
            return;
        }
        match self.try_scan(manual) {
            Ok(()) => {}
            Err(error) => self.error = Some(error),
        }
    }

    fn try_scan(&mut self, manual: bool) -> Result<(), String> {
        let capture = self.screen.capture(self.settings.monitor.as_deref())?;
        let frame = Frame::new(
            &capture.data,
            capture.width,
            capture.height,
            capture.width * 4,
            capture.format,
        )
        .ok_or("capture invalide")?;
        let titles: Vec<_> = find_title_bars(&frame)
            .into_iter()
            .map(|b| b.title)
            .collect();
        if titles.is_empty() {
            self.titles.clear();
            if manual {
                self.show(Content::NoWindow, Some(MESSAGE_DISPLAY));
            } else if self.hide_at.is_none() {
                self.lost();
            }
            return Ok(());
        }
        if !manual && titles == self.titles {
            return Ok(());
        }

        let mut first_text = None;
        let mut content = None;
        for title in &titles {
            let text = self.reader.read(title).map_err(|e| e.to_string())?.text;
            content = self.lookup(&text);
            if content.is_some() {
                break;
            }
            first_text.get_or_insert(text);
        }
        self.titles = titles;
        // En auto-scan, l'objet reste affiché tant que sa fenêtre est ouverte.
        let duration = (!self.settings.auto_scan).then_some(MANUAL_DISPLAY);
        match content {
            Some(content) => self.show(content, duration),
            None if manual => self.show(
                Content::Unknown(first_text.unwrap_or_default()),
                Some(MESSAGE_DISPLAY),
            ),
            None => self.lost(),
        }
        Ok(())
    }

    fn lookup(&self, text: &str) -> Option<Content> {
        let data = self.data.as_ref()?;
        let item = |index: usize| data.catalog().items.get(index).cloned();
        match data.matcher.find(text) {
            MatchOutcome::None => None,
            MatchOutcome::Unique { index, .. } => item(index).map(|i| Content::Item(Box::new(i))),
            MatchOutcome::Ambiguous { candidates } => Some(Content::Choices(
                candidates.iter().filter_map(|c| item(c.0)).collect(),
            )),
        }
    }
}

/// Boucle du fil de travail. S'arrête quand l'interface ferme le canal.
pub fn run(
    mut engine: Engine,
    commands: Receiver<Command>,
    sender: Sender<Command>,
    cache: PathBuf,
    shared: SharedView,
    on_change: impl Fn(),
) {
    let mut reload_at = Some(Instant::now());
    let mut scan_at = Instant::now();
    loop {
        let now = Instant::now();
        if let (Some(at), Some(mode)) = (reload_at, engine.settings.mode)
            && now >= at
        {
            let first = engine.data.is_none();
            spawn_loader(
                mode,
                engine.settings.lang,
                first,
                cache.clone(),
                sender.clone(),
            );
            reload_at = Some(now + REFRESH);
        }

        let interval = Duration::from_millis(engine.settings.interval_ms.clamp(100, 5000));
        let wait = if engine.settings.auto_scan {
            scan_at.saturating_duration_since(now)
        } else {
            interval
        };
        match commands.recv_timeout(wait) {
            Ok(Command::Scan) => engine.scan(true),
            Ok(Command::Dismiss) => engine.dismiss(),
            Ok(Command::Pin(pinned)) => engine.pin(pinned),
            Ok(Command::Configure(settings)) => {
                let before = (engine.settings.mode, engine.settings.lang);
                engine.configure(*settings);
                if before != (engine.settings.mode, engine.settings.lang) {
                    reload_at = Some(Instant::now());
                }
            }
            Ok(Command::Data(data)) => {
                if data.loaded.warning.is_some() {
                    reload_at = Some(Instant::now() + RETRY);
                }
                engine.set_data(*data);
            }
            Ok(Command::Icon(id, bytes)) => engine.set_icon(id, bytes),
            Ok(Command::History(mode, id, ranges)) => engine.set_history(mode, id, ranges),
            Ok(Command::DataError(mode, lang, error)) => {
                if (Some(mode), lang) == (engine.settings.mode, engine.settings.lang) {
                    engine.error = Some(error);
                    reload_at = Some(Instant::now() + RETRY);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if engine.settings.auto_scan {
                    engine.scan(false);
                    scan_at = Instant::now() + interval;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
        engine.expire(Instant::now());
        for request in engine.take_requests() {
            spawn_request(request, sender.clone());
        }

        let view = engine.view();
        let mut current = shared.lock();
        let changed = current.content != view.content
            || current.mode != view.mode
            || current.pinned != view.pinned
            || current.ranges != view.ranges
            || current.icons.len() != view.icons.len()
            || view.icons.keys().any(|id| !current.icons.contains_key(id))
            || current.error != view.error
            || current.data.as_ref().map(|d| d.fetched_at)
                != view.data.as_ref().map(|d| d.fetched_at);
        *current = view;
        drop(current);
        if changed {
            on_change();
        }
    }
}

fn decode(bytes: &[u8]) -> Option<Arc<ColorImage>> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(Arc::new(ColorImage::from_rgba_unmultiplied(size, &image)))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Icône ou historique, téléchargés dans un fil à part pour ne pas retarder les scans.
fn spawn_request(request: Request, sender: Sender<Command>) {
    std::thread::spawn(move || {
        let command = match request {
            Request::Icon { id, path } => {
                let client = Client::with_base_url(ASSETS.trim_end_matches('/'));
                let bytes = match tpc_core::Fetcher::fetch(&client, &path, None) {
                    Ok(tpc_core::Fetched::Body { bytes, .. }) => Some(bytes),
                    _ => None,
                };
                Command::Icon(id, bytes)
            }
            Request::History { mode, id, current } => {
                let ranges = history::fetch(&Client::default(), mode, &id)
                    .ok()
                    .map(|points| history::ranges(&points, now_ms(), current));
                Command::History(mode, id, ranges)
            }
        };
        let _ = sender.send(command);
    });
}

/// Charge les prix hors du fil de travail : d'abord le cache, puis l'API.
fn spawn_loader(
    mode: GameMode,
    lang: Lang,
    use_cache: bool,
    cache: PathBuf,
    sender: Sender<Command>,
) {
    std::thread::spawn(move || {
        let store = Store::new(cache);
        let send = |loaded| {
            let data = Box::new(Data::new(mode, lang, loaded));
            let _ = sender.send(Command::Data(data));
        };
        if use_cache && let Ok(loaded) = load_cached(&store, mode, lang) {
            send(loaded);
        }
        match load(&Client::default(), &store, mode, lang) {
            Ok(loaded) => send(loaded),
            Err(e) => {
                let _ = sender.send(Command::DataError(mode, lang, e.to_string()));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::Capture;
    use std::cell::RefCell;
    use std::rc::Rc;
    use tpc_vision::PixelFormat;

    /// Écran vide, ou titre public de la v1 replacé dans une fenêtre dessinée.
    fn picture(window: bool) -> Capture {
        let (w, h) = (1300, 400);
        let mut image = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 255]));
        if window {
            let source =
                image::load_from_memory(include_bytes!("../../vision/tests/fixtures/v1-overlay.png"))
                    .unwrap()
                    .to_rgba8();
            for (x, y) in (0..1060).flat_map(|x| (0..27).map(move |y| (x, y))) {
                image.put_pixel(100 + x, 60 + y, image::Rgba([25, 27, 27, 255]));
            }
            for (x, y) in (0..240).flat_map(|x| (0..23).map(move |y| (x, y))) {
                let p = *source.get_pixel(5 + x, 5 + y);
                if p.0[0] > 60 {
                    image.put_pixel(105 + x, 62 + y, p);
                }
            }
            for (x, y) in (0..32).flat_map(|x| (0..22).map(move |y| (x, y))) {
                image.put_pixel(1120 + x, 63 + y, image::Rgba([70, 12, 14, 255]));
            }
        }
        Capture {
            data: image.into_raw(),
            width: w as usize,
            height: h as usize,
            format: PixelFormat::Rgba,
        }
    }

    struct FakeScreen(Rc<RefCell<bool>>);

    impl Screen for FakeScreen {
        fn capture(&mut self, _: Option<&str>) -> Result<Capture, String> {
            Ok(picture(*self.0.borrow()))
        }
    }

    fn data(mode: GameMode, price: i64) -> Data {
        let items = format!(
            r#"{{"data":{{"items":{{"a":{{"id":"a","name":"n","normalizedName":"x","lastLowPrice":{price}}}}}}}}}"#
        );
        let catalog = Catalog::parse(
            items.as_bytes(),
            br#"{"data":{"n":"Rechargeable battery"}}"#,
            br#"{"data":{}}"#,
        )
        .unwrap();
        Data::new(
            mode,
            Lang::Fr,
            Loaded {
                catalog,
                stale: false,
                fetched_at: 1,
                warning: None,
            },
        )
    }

    fn engine(auto_scan: bool) -> (Engine, Rc<RefCell<bool>>) {
        let window = Rc::new(RefCell::new(true));
        let settings = Settings {
            mode: Some(GameMode::Pve),
            auto_scan,
            ..Settings::default()
        };
        let screen = Box::new(FakeScreen(window.clone()));
        (
            Engine::new(settings, screen, crate::reader().unwrap()),
            window,
        )
    }

    fn shown_price(e: &Engine) -> Option<i64> {
        match &e.content {
            Content::Item(item) => item.flea.as_ref()?.last_low,
            _ => None,
        }
    }

    #[test]
    fn auto_scan_follows_the_window() {
        let (mut e, window) = engine(true);
        e.scan(false);
        assert_eq!(e.content, Content::Hidden);
        e.set_data(data(GameMode::Pve, 111));
        e.scan(false);
        assert_eq!(shown_price(&e), Some(111));

        // Fermé à la main : ne revient pas tant que le titre est le même.
        e.dismiss();
        e.scan(false);
        assert_eq!(e.content, Content::Hidden);

        e.set_data(data(GameMode::Pve, 222));
        e.scan(false);
        assert_eq!(shown_price(&e), Some(222));
        *window.borrow_mut() = false;
        e.scan(false);
        assert_eq!(e.content, Content::Hidden);
    }

    #[test]
    fn manual_scan_expires() {
        let (mut e, window) = engine(false);
        e.scan(true);
        assert_eq!(e.content, Content::Loading);
        e.set_data(data(GameMode::Pve, 111));
        e.scan(true);
        assert_eq!(shown_price(&e), Some(111));
        e.expire(Instant::now());
        assert_eq!(shown_price(&e), Some(111));
        e.expire(Instant::now() + MANUAL_DISPLAY);
        assert_eq!(e.content, Content::Hidden);
        *window.borrow_mut() = false;
        e.scan(true);
        assert_eq!(e.content, Content::NoWindow);
    }

    #[test]
    fn pinned_item_stays() {
        let (mut e, window) = engine(true);
        e.set_data(data(GameMode::Pve, 111));
        e.pin(true);
        assert!(!e.pinned, "rien à épingler");
        e.scan(false);
        e.pin(true);
        *window.borrow_mut() = false;
        e.scan(false);
        e.scan(true);
        assert_eq!(shown_price(&e), Some(111));

        // Un nouvel objet remplace l'ancien, toujours épinglé.
        *window.borrow_mut() = true;
        e.set_data(data(GameMode::Pve, 222));
        e.scan(false);
        assert_eq!(shown_price(&e), Some(222));
        assert!(e.pinned);

        e.dismiss();
        assert_eq!(e.content, Content::Hidden);
        assert!(!e.pinned);
    }

    #[test]
    fn pinned_manual_scan_does_not_expire() {
        let (mut e, _) = engine(false);
        e.set_data(data(GameMode::Pve, 111));
        e.scan(true);
        e.pin(true);
        e.expire(Instant::now() + MANUAL_DISPLAY);
        assert_eq!(shown_price(&e), Some(111));
    }

    #[test]
    fn icon_and_history_are_requested_once() {
        let (mut e, _) = engine(true);
        let mut d = data(GameMode::Pve, 111);
        let id = d.loaded.catalog.items[0].id.clone();
        d.loaded.catalog.items[0].icon_link = Some(format!("{ASSETS}{id}-icon.webp"));
        e.set_data(d);
        e.scan(false);
        let requests = e.take_requests();
        assert_eq!(
            requests,
            vec![
                Request::Icon {
                    id: id.clone(),
                    path: format!("{id}-icon.webp")
                },
                Request::History {
                    mode: GameMode::Pve,
                    id: id.clone(),
                    current: Some(111),
                },
            ]
        );
        e.scan(true);
        assert!(e.take_requests().is_empty());

        let range = PriceRange {
            hours: 24,
            min: 1,
            max: 2,
        };
        e.set_history(GameMode::Pve, id.clone(), Some(vec![range]));
        assert_eq!(e.view().ranges, vec![range]);
        // Le PvP n'affiche jamais l'historique PvE.
        e.settings.mode = Some(GameMode::Regular);
        assert!(e.view().ranges.is_empty());
    }

    #[test]
    fn modes_never_mix() {
        let (mut e, _) = engine(true);
        e.set_data(data(GameMode::Regular, 999));
        assert!(e.data.is_none());
        e.set_data(data(GameMode::Pve, 111));
        e.scan(false);
        let regular = Settings {
            mode: Some(GameMode::Regular),
            ..e.settings.clone()
        };
        e.configure(regular);
        assert_eq!(e.content, Content::Hidden);
        assert!(e.data.is_none());
    }
}
