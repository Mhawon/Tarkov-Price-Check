//! Mesure la recherche sur tout le catalogue réel, avec des erreurs de lecture simulées.
//! `cargo run --release -p tpc-core --example robustness -- <dossier de cache>`

use std::time::Instant;
use tpc_core::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("dossier de cache manquant")?;
    for lang in [Lang::Fr, Lang::En] {
        let c = load(
            &Client::default(),
            &Store::new(&dir),
            GameMode::Regular,
            lang,
        )?
        .catalog;
        let m = Matcher::new(&c);
        type Damage = fn(&str) -> String;
        let cases: [(&str, Damage); 4] = [
            ("exact", str::to_owned),
            ("dernier caractère perdu", |s| {
                let mut s = s.to_owned();
                s.pop();
                s
            }),
            ("une lettre fausse", |s| {
                let mut v: Vec<char> = s.chars().collect();
                let mid = v.len() / 2;
                if let Some(p) = (mid..v.len()).find(|&p| v[p].is_alphabetic()) {
                    v[p] = if v[p] == 'z' { 'w' } else { 'z' };
                }
                v.into_iter().collect()
            }),
            ("un chiffre faux", |s| {
                let mut v: Vec<char> = s.chars().collect();
                if let Some(d) = v.iter_mut().rev().find(|c| c.is_ascii_digit()) {
                    *d = if *d == '3' { '8' } else { '3' };
                }
                v.into_iter().collect()
            }),
        ];
        for (label, damage) in cases {
            let start = Instant::now();
            let (mut good, mut doubt, mut wrong, mut none, mut n) = (0, 0, 0, 0, 0);
            for item in c.items.iter().step_by(5) {
                n += 1;
                match m.find(&damage(&item.name)) {
                    MatchOutcome::Unique { index, .. } if c.items[index].name == item.name => {
                        good += 1
                    }
                    MatchOutcome::Unique { .. } => wrong += 1,
                    MatchOutcome::Ambiguous { .. } => doubt += 1,
                    MatchOutcome::None => none += 1,
                }
            }
            println!(
                "{} {label}: n={n} juste={good} doute={doubt} faux={wrong} rien={none} ({:.2} ms/recherche)",
                lang.as_str(),
                start.elapsed().as_secs_f64() * 1e3 / f64::from(n)
            );
        }
    }
    Ok(())
}
