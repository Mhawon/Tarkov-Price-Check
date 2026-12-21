//! Cache disque : un fichier par ressource (une ligne de métadonnées, puis le corps).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

static COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct Meta {
    etag: Option<String>,
    fetched_at: u64,
    len: usize,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub etag: Option<String>,
    /// Secondes Unix.
    pub fetched_at: u64,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn path(&self, resource: &str) -> PathBuf {
        self.dir
            .join(format!("{}.cache", resource.replace('/', "-")))
    }

    /// Un fichier absent, tronqué ou corrompu compte comme « pas de cache ».
    pub fn read(&self, resource: &str) -> Option<Entry> {
        let mut raw = fs::read(self.path(resource)).ok()?;
        let split = raw.iter().position(|b| *b == b'\n')?;
        let meta: Meta = serde_json::from_slice(raw.get(..split)?).ok()?;
        let body = raw.split_off(split + 1);
        (body.len() == meta.len).then_some(Entry {
            etag: meta.etag,
            fetched_at: meta.fetched_at,
            body,
        })
    }

    pub fn write(&self, resource: &str, body: &[u8], etag: Option<&str>) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let meta = serde_json::to_vec(&Meta {
            etag: etag.map(str::to_owned),
            fetched_at: now(),
            len: body.len(),
        })?;
        let temp = self.dir.join(format!(
            ".{}-{}.tmp",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let result =
            write_file(&temp, &meta, body).and_then(|()| fs::rename(&temp, self.path(resource)));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}

fn write_file(path: &Path, meta: &[u8], body: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(meta)?;
    file.write_all(b"\n")?;
    file.write_all(body)?;
    file.sync_all()
}
