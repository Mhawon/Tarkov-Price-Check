use std::collections::HashMap;
use std::sync::Mutex;

use tpc_core::*;

const ITEMS: &[u8] = include_bytes!("fixtures/items.json");
const FR: &[u8] = include_bytes!("fixtures/items_fr.json");
const EN: &[u8] = include_bytes!("fixtures/items_en.json");
const TRADERS: &[u8] = include_bytes!("fixtures/traders.json");

fn catalog(names: &[u8]) -> Catalog {
    Catalog::parse(ITEMS, names, TRADERS).unwrap()
}

/// Catalogue minimal : seuls les noms comptent.
fn named(names: &[&str]) -> Catalog {
    let items: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(i, _)| format!(r#""{i:03}":{{"id":"{i:03}","name":"n{i}","normalizedName":"x"}}"#))
        .collect();
    let map: HashMap<String, &&str> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (format!("n{i}"), n))
        .collect();
    Catalog::parse(
        format!(r#"{{"data":{{"items":{{{}}}}}}}"#, items.join(",")).as_bytes(),
        serde_json::json!({ "data": map }).to_string().as_bytes(),
        br#"{"data":{}}"#,
    )
    .unwrap()
}

fn unique(c: &Catalog, text: &str) -> String {
    match Matcher::new(c).find(text) {
        MatchOutcome::Unique { index, .. } => c.items[index].name.clone(),
        other => panic!("{text} : {other:?}"),
    }
}

fn ambiguous(c: &Catalog, text: &str) -> usize {
    match Matcher::new(c).find(text) {
        MatchOutcome::Ambiguous { candidates } => candidates.len(),
        other => panic!("{text} : {other:?}"),
    }
}

#[test]
fn real_data_is_parsed() {
    let c = catalog(EN);
    assert_eq!(c.skipped, 0);
    let item = c
        .items
        .iter()
        .find(|i| i.name == "Rechargeable battery")
        .unwrap();
    assert!(item.best_trader.is_some());
    assert!(item.price_per_slot().unwrap() > 0);
    assert!(
        c.items
            .iter()
            .filter(|i| i.no_flea)
            .all(|i| i.flea.is_none())
    );
}

#[test]
fn best_trader_is_compared_in_roubles() {
    let items = br#"{"data":{"items":{"a":{"id":"a","name":"k","normalizedName":"slug","width":2,"height":1,
        "lastLowPrice":null,"sellToTrader":[
        {"trader":"p","price":54,"priceRUB":6622,"currency":"USD"},
        {"trader":"t","price":5000,"priceRUB":5000,"currency":"RUB"},
        {"trader":"inconnu","price":9999,"priceRUB":9999,"currency":"RUB"}]},
        "b":{"id":42}}}}"#;
    let traders =
        br#"{"data":{"p":{"normalizedName":"peacekeeper"},"t":{"normalizedName":"therapist"}}}"#;
    let c = Catalog::parse(items, br#"{"data":{}}"#, traders).unwrap();
    assert_eq!((c.items.len(), c.skipped), (1, 1));
    let item = &c.items[0];
    assert_eq!(item.name, "slug");
    assert_eq!(item.flea, None);
    assert_eq!(item.best_trader.as_ref().unwrap().trader, "peacekeeper");
    assert_eq!(item.price_per_slot(), Some(3311));
}

#[test]
fn empty_catalog_is_an_error() {
    let empty = br#"{"data":{"items":{}}}"#;
    assert!(matches!(
        Catalog::parse(empty, FR, TRADERS),
        Err(Error::EmptyCatalog)
    ));
}

#[test]
fn tolerates_ocr_mistakes() {
    let c = catalog(EN);
    for text in [
        "Rechargeable battery",
        "rechargeablebattery",
        "Rechargeab1e battery",
        "Rechargeable batt",
        "Rechargeahle hattery",
    ] {
        assert_eq!(unique(&c, text), "Rechargeable battery");
    }
    let c = catalog(FR);
    assert_eq!(
        unique(&c, "Fusil d’assaut Colt M4A1 5.56x45mm"),
        "Fusil d'assaut Colt M4A1 5,56 x 45 mm"
    );
}

#[test]
fn homonyms_are_ambiguous() {
    assert_eq!(ambiguous(&catalog(FR), "Bandana"), 2);
    // Même clé, mais la ponctuation permet de trancher.
    assert_eq!(unique(&named(&["AB-12", "AB 12"]), "ab 12"), "AB 12");
}

#[test]
fn doubtful_numbers_are_not_guessed() {
    let c = named(&["Chargeur PMAG 20 coups", "Chargeur PMAG 30 coups"]);
    assert_eq!(
        unique(&c, "Chargeur PMAG 30 coup"),
        "Chargeur PMAG 30 coups"
    );
    assert_eq!(
        unique(&c, "Chargeur PMAG 3O coups"),
        "Chargeur PMAG 30 coups"
    );
    assert_eq!(ambiguous(&c, "Chargeur PMAG 80 coups"), 2);
    assert_eq!(ambiguous(&c, "Chargeur PMAG"), 2);
    assert_eq!(
        ambiguous(
            &named(&["Chargeur PMAG 20 coups"]),
            "Chargeur PMAG 80 coups"
        ),
        1
    );
}

#[test]
fn unrelated_text_matches_nothing() {
    let m = Matcher::new(&catalog(FR));
    for text in [
        "",
        "  ",
        "ab",
        "...",
        "Vendre au marchand maintenant",
        "zzzzzzzzzzzz",
    ] {
        assert_eq!(m.find(text), MatchOutcome::None, "{text}");
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Behaviour {
    Ok,
    Down,
    Garbage,
}

struct Fake {
    behaviour: Mutex<Behaviour>,
    not_modified: Mutex<usize>,
}

impl Fake {
    fn new() -> Self {
        Self {
            behaviour: Mutex::new(Behaviour::Ok),
            not_modified: Mutex::new(0),
        }
    }
    fn set(&self, b: Behaviour) {
        *self.behaviour.lock().unwrap() = b;
    }
}

impl Fetcher for Fake {
    fn fetch(&self, path: &str, etag: Option<&str>) -> Result<Fetched, Error> {
        match *self.behaviour.lock().unwrap() {
            Behaviour::Down => {
                return Err(Error::Status {
                    status: 410,
                    path: path.into(),
                });
            }
            Behaviour::Garbage => {
                return Ok(Fetched::Body {
                    bytes: b"<html>".to_vec(),
                    etag: Some("bad".into()),
                });
            }
            Behaviour::Ok => {}
        }
        if etag == Some("v1") {
            *self.not_modified.lock().unwrap() += 1;
            return Ok(Fetched::NotModified);
        }
        let bytes = match path {
            "regular/items" => ITEMS,
            "regular/items_fr" => FR,
            "regular/traders" => TRADERS,
            other => panic!("{other}"),
        };
        Ok(Fetched::Body {
            bytes: bytes.to_vec(),
            etag: Some("v1".into()),
        })
    }
}

#[test]
fn loading_uses_the_cache_safely() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("cache"));
    let fake = Fake::new();
    let run = || load(&fake, &store, GameMode::Regular, Lang::Fr);

    fake.set(Behaviour::Down);
    assert!(matches!(run(), Err(Error::Status { status: 410, .. })));

    fake.set(Behaviour::Ok);
    let first = run().unwrap();
    assert!(!first.stale && first.warning.is_none());
    assert!(!run().unwrap().stale);
    assert_eq!(*fake.not_modified.lock().unwrap(), 3);

    for behaviour in [Behaviour::Down, Behaviour::Garbage] {
        fake.set(behaviour);
        let loaded = run().unwrap();
        assert!(loaded.stale && loaded.warning.is_some());
        assert_eq!(loaded.catalog.items.len(), first.catalog.items.len());
    }

    // Fichier tronqué : ignoré, puis réparé au chargement suivant.
    let path = store.path("regular/items");
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    assert!(matches!(
        load_cached(&store, GameMode::Regular, Lang::Fr),
        Err(Error::NoCache)
    ));
    fake.set(Behaviour::Ok);
    assert!(!run().unwrap().stale);

    // Cache lisible mais incohérent, que l'API déclare inchangé : retéléchargé.
    store.write("regular/items", b"{}", Some("v1")).unwrap();
    assert!(!run().unwrap().stale);
    assert!(load_cached(&store, GameMode::Regular, Lang::Fr).is_ok());
}

/// Réseau réel : `cargo test -p tpc-core -- --ignored`
#[test]
#[ignore]
fn live_api() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    for mode in [GameMode::Regular, GameMode::Pve] {
        for lang in [Lang::Fr, Lang::En] {
            let loaded = load(&Client::default(), &store, mode, lang).unwrap();
            assert!(!loaded.stale && loaded.catalog.items.len() > 4000);
            assert_eq!(loaded.catalog.skipped, 0);
        }
    }
}
