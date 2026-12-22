//! Construction du catalogue d'objets et stratégie de chargement (réseau puis cache).

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

use crate::api::{Error, Fetched, Fetcher, GameMode, Lang};
use crate::cache::{Entry, Store, now};

#[derive(Debug, Clone, PartialEq)]
pub struct FleaPrice {
    pub last_low: Option<i64>,
    pub avg_24h: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraderPrice {
    /// Nom normalisé, par exemple `therapist`.
    pub trader: String,
    pub price: i64,
    pub currency: String,
    pub price_rub: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub normalized_name: String,
    /// Interdit à la vente sur le marché aux puces.
    pub no_flea: bool,
    pub flea: Option<FleaPrice>,
    pub best_trader: Option<TraderPrice>,
    pub slots: u32,
    pub updated: Option<String>,
    /// Icône 64×64 sur assets.tarkov.dev.
    pub icon_link: Option<String>,
}

impl Item {
    /// Meilleur prix de vente connu (hors commission du marché), par case d'inventaire.
    pub fn price_per_slot(&self) -> Option<i64> {
        let flea = self.flea.as_ref().and_then(|f| f.last_low.or(f.avg_24h));
        let trader = self.best_trader.as_ref().map(|t| t.price_rub);
        flea.max(trader).map(|p| p / i64::from(self.slots.max(1)))
    }
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub items: Vec<Item>,
    /// Objets ignorés car leur format n'est pas reconnu.
    pub skipped: usize,
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct RawItems {
    // Décodés un par un : un objet au format inattendu ne doit pas bloquer les autres.
    items: BTreeMap<String, Box<RawValue>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawItem {
    id: String,
    name: String,
    short_name: Option<String>,
    normalized_name: String,
    #[serde(default)]
    types: Vec<String>,
    last_low_price: Option<i64>,
    avg24h_price: Option<i64>,
    width: Option<u32>,
    height: Option<u32>,
    updated: Option<String>,
    icon_link: Option<String>,
    sell_to_trader: Option<Vec<RawSell>>,
}

#[derive(Deserialize)]
struct RawSell {
    trader: String,
    price: i64,
    #[serde(rename = "priceRUB")]
    price_rub: i64,
    currency: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTrader {
    normalized_name: String,
}

fn decode<T: DeserializeOwned>(what: &'static str, bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice::<Envelope<T>>(bytes)
        .map(|e| e.data)
        .map_err(|source| Error::Parse { what, source })
}

impl Catalog {
    pub fn parse(items: &[u8], names: &[u8], traders: &[u8]) -> Result<Self, Error> {
        let raw: RawItems = decode("objets", items)?;
        let names: HashMap<String, String> = decode("noms", names)?;
        let traders: HashMap<String, RawTrader> = decode("marchands", traders)?;

        let total = raw.items.len();
        let items: Vec<Item> = raw
            .items
            .into_values()
            .filter_map(|json| serde_json::from_str::<RawItem>(json.get()).ok())
            .map(|item| build_item(item, &names, &traders))
            .collect();
        if items.is_empty() {
            return Err(Error::EmptyCatalog);
        }
        Ok(Self {
            skipped: total - items.len(),
            items,
        })
    }
}

fn build_item(
    raw: RawItem,
    names: &HashMap<String, String>,
    traders: &HashMap<String, RawTrader>,
) -> Item {
    let no_flea = raw.types.iter().any(|t| t == "noFlea");
    let flea = FleaPrice {
        last_low: raw.last_low_price,
        avg_24h: raw.avg24h_price,
    };
    let has_price = flea.last_low.is_some() || flea.avg_24h.is_some();
    let translate = |key: &str| {
        names
            .get(key)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(&raw.normalized_name)
            .clone()
    };
    Item {
        name: translate(&raw.name),
        short_name: raw.short_name.as_deref().map(translate).unwrap_or_default(),
        no_flea,
        flea: (!no_flea && has_price).then_some(flea),
        best_trader: raw
            .sell_to_trader
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                Some(TraderPrice {
                    trader: traders.get(&s.trader)?.normalized_name.clone(),
                    price: s.price,
                    currency: s.currency,
                    price_rub: s.price_rub,
                })
            })
            .max_by_key(|t| t.price_rub),
        slots: raw.width.unwrap_or(1).max(1) * raw.height.unwrap_or(1).max(1),
        updated: raw.updated,
        icon_link: raw.icon_link,
        id: raw.id,
        normalized_name: raw.normalized_name,
    }
}

#[derive(Debug)]
pub struct Loaded {
    pub catalog: Catalog,
    /// Vrai si l'API n'a pas pu être consultée et que les données viennent du cache.
    pub stale: bool,
    /// Secondes Unix de la dernière vérification connue.
    pub fetched_at: u64,
    pub warning: Option<String>,
}

fn resources(mode: GameMode, lang: Lang) -> [String; 3] {
    let mode = mode.as_str();
    [
        format!("{mode}/items"),
        format!("{mode}/items_{}", lang.as_str()),
        format!("{mode}/traders"),
    ]
}

/// Charge uniquement depuis le disque, pour un démarrage immédiat.
pub fn load_cached(store: &Store, mode: GameMode, lang: Lang) -> Result<Loaded, Error> {
    let [items, names, traders] = resources(mode, lang).map(|r| store.read(&r));
    let (Some(items), Some(names), Some(traders)) = (items, names, traders) else {
        return Err(Error::NoCache);
    };
    Ok(Loaded {
        catalog: Catalog::parse(&items.body, &names.body, &traders.body)?,
        stale: true,
        fetched_at: items.fetched_at,
        warning: None,
    })
}

/// Interroge l'API, met le cache à jour, et se replie sur le cache en cas d'échec.
pub fn load(
    fetcher: &dyn Fetcher,
    store: &Store,
    mode: GameMode,
    lang: Lang,
) -> Result<Loaded, Error> {
    // Second essai sans ETag : un cache lisible mais incohérent ne doit pas rester bloqué sur 304.
    let fresh = refresh(fetcher, store, mode, lang, true).or_else(|error| match error {
        Error::Parse { .. } | Error::EmptyCatalog => refresh(fetcher, store, mode, lang, false),
        other => Err(other),
    });
    fresh.or_else(|error| match load_cached(store, mode, lang) {
        Ok(mut cached) => {
            cached.warning = Some(error.to_string());
            Ok(cached)
        }
        Err(_) => Err(error),
    })
}

struct Resource {
    entry: Entry,
    changed: bool,
}

fn refresh(
    fetcher: &dyn Fetcher,
    store: &Store,
    mode: GameMode,
    lang: Lang,
    conditional: bool,
) -> Result<Loaded, Error> {
    let paths = resources(mode, lang);
    let get = |path: &str| -> Result<Resource, Error> {
        let cached = if conditional { store.read(path) } else { None };
        let etag = cached.as_ref().and_then(|c| c.etag.as_deref());
        match (fetcher.fetch(path, etag)?, cached) {
            (Fetched::Body { bytes, etag }, _) => Ok(Resource {
                entry: Entry {
                    etag,
                    fetched_at: now(),
                    body: bytes,
                },
                changed: true,
            }),
            (Fetched::NotModified, Some(entry)) => Ok(Resource {
                entry,
                changed: false,
            }),
            (Fetched::NotModified, None) => Err(Error::Status {
                status: 304,
                path: path.to_owned(),
            }),
        }
    };
    let [items, names, traders] = std::thread::scope(|scope| {
        paths
            .each_ref()
            .map(|path| scope.spawn(|| get(path)))
            .map(|handle| match handle.join() {
                Ok(result) => result,
                Err(panic) => std::panic::resume_unwind(panic),
            })
    });
    let parts = [items?, names?, traders?];
    let [items, names, traders] = &parts;
    let catalog = Catalog::parse(&items.entry.body, &names.entry.body, &traders.entry.body)?;

    // Le cache n'est remplacé qu'après validation de l'ensemble.
    let mut warning = None;
    for (path, part) in paths.iter().zip(&parts).filter(|(_, p)| p.changed) {
        if let Err(e) = store.write(path, &part.entry.body, part.entry.etag.as_deref()) {
            warning = Some(Error::from(e).to_string());
        }
    }
    Ok(Loaded {
        catalog,
        stale: false,
        fetched_at: now(),
        warning,
    })
}
