//! Cœur de Tarkov Price Check : prix tarkov.dev, cache disque et recherche de noms.
//! Aucune dépendance à Windows ni à l'interface.

pub mod api;
pub mod cache;
pub mod catalog;
pub mod history;
pub mod icons;
pub mod matcher;

pub use api::{Client, Error, Fetched, Fetcher, GameMode, Lang};
pub use cache::Store;
pub use catalog::{Catalog, FleaPrice, Item, Loaded, TraderPrice, load, load_cached};
pub use history::{PricePoint, PriceRange};
pub use icons::IconPack;
pub use matcher::{MatchOutcome, Matcher};
