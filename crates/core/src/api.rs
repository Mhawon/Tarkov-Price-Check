//! Accès HTTP à l'API JSON de tarkov.dev.

use std::time::Duration;

use serde::{Deserialize, Serialize};

const BASE_URL: &str = "https://json.tarkov.dev";
const MAX_BODY: u64 = 64 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("réseau indisponible pour {path} : {message}")]
    Network { path: String, message: String },
    #[error("l'API a répondu HTTP {status} pour {path}")]
    Status { status: u16, path: String },
    #[error("données illisibles ({what}) : {source}")]
    Parse {
        what: &'static str,
        source: serde_json::Error,
    },
    #[error("l'API n'a renvoyé aucun objet utilisable")]
    EmptyCatalog,
    #[error("aucune donnée en cache")]
    NoCache,
    #[error("cache disque : {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameMode {
    #[default]
    Regular,
    Pve,
}

impl GameMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Pve => "pve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Fr,
    #[default]
    En,
}

impl Lang {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Fetched {
    /// La version déjà en cache est toujours valable.
    NotModified,
    Body {
        bytes: Vec<u8>,
        etag: Option<String>,
    },
}

/// Source des données, remplaçable dans les tests.
pub trait Fetcher: Sync {
    fn fetch(&self, path: &str, etag: Option<&str>) -> Result<Fetched, Error>;
}

pub struct Client {
    agent: ureq::Agent,
    base_url: String,
}

impl Default for Client {
    fn default() -> Self {
        Self::with_base_url(BASE_URL)
    }
}

impl Client {
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .user_agent(concat!("tarkov-price-check/", env!("CARGO_PKG_VERSION")))
            .build();
        Self {
            agent: config.into(),
            base_url: base_url.into(),
        }
    }
}

impl Fetcher for Client {
    fn fetch(&self, path: &str, etag: Option<&str>) -> Result<Fetched, Error> {
        let network = |e: ureq::Error| Error::Network {
            path: path.to_owned(),
            message: e.to_string(),
        };
        let mut request = self.agent.get(format!("{}/{path}", self.base_url));
        if let Some(etag) = etag {
            request = request.header("If-None-Match", etag);
        }
        let mut response = request.call().map_err(network)?;
        match response.status().as_u16() {
            304 => Ok(Fetched::NotModified),
            200..=299 => {
                let etag = response
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
                let bytes = response
                    .body_mut()
                    .with_config()
                    .limit(MAX_BODY)
                    .read_to_vec()
                    .map_err(network)?;
                Ok(Fetched::Body { bytes, etag })
            }
            status => Err(Error::Status {
                status,
                path: path.to_owned(),
            }),
        }
    }
}
