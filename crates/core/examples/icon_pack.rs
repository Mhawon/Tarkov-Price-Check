//! Construit le pack d'icônes intégré à l'exécutable (voir `tpc_core::icons`).
//!
//! `cargo run --release -p tpc-core --example icon_pack -- <fichier de sortie>`

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use tpc_core::{Client, Fetched, Fetcher};

const ASSETS: &str = "https://assets.tarkov.dev/";
const THREADS: usize = 8;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage : icon_pack <sortie>")?;
    let client = Client::default();
    // Les deux modes, au cas où un objet n'existe que dans l'un.
    let mut links = BTreeMap::new();
    for mode in ["regular", "pve"] {
        let Fetched::Body { bytes, .. } = client.fetch(&format!("{mode}/items"), None)? else {
            return Err("réponse vide".into());
        };
        let json: serde_json::Value = serde_json::from_slice(&bytes)?;
        let items = json["data"]["items"]
            .as_object()
            .ok_or("format inattendu")?;
        for item in items.values() {
            if let (Some(id), Some(link)) = (item["id"].as_str(), item["iconLink"].as_str())
                && let Some(path) = link.strip_prefix(ASSETS)
            {
                links.insert(id.to_owned(), path.to_owned());
            }
        }
    }
    let total = links.len();
    eprintln!("{total} icônes à télécharger");

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(concat!("tarkov-price-check/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let queue = Mutex::new(links.into_iter());
    let icons = Mutex::new(Vec::with_capacity(total));
    let failed = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                loop {
                    let Some((id, path)) = queue.lock().unwrap().next() else {
                        return;
                    };
                    let body = (0..3).find_map(|attempt| {
                        std::thread::sleep(Duration::from_millis(500 * attempt));
                        let mut response = agent.get(format!("{ASSETS}{path}")).call().ok()?;
                        response.body_mut().read_to_vec().ok()
                    });
                    match body {
                        Some(bytes) => icons.lock().unwrap().push((id, bytes)),
                        None => failed.lock().unwrap().push(id),
                    }
                }
            });
        }
    });

    let icons = icons.into_inner()?;
    let failed = failed.into_inner()?;
    let size: usize = icons.iter().map(|i| i.1.len()).sum();
    eprintln!(
        "{} icônes ({:.1} Mo), {} échecs",
        icons.len(),
        size as f64 / 1e6,
        failed.len()
    );
    // Quelques échecs passent (téléchargés plus tard par l'appli), pas une panne générale.
    if failed.len() * 20 > total {
        return Err(format!("trop d'échecs : {}", failed.len()).into());
    }
    std::fs::write(&out, tpc_core::icons::build(icons))?;
    Ok(())
}
