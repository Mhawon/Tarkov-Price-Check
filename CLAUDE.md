# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Outil Windows de prix pour Escape from Tarkov, en cours de réécriture de C#/WPF vers Rust (branche `rust-rewrite`). L'avancement est suivi dans `README.md`.

## Commandes

```sh
cargo test                                     # tests hors ligne
cargo test -p tpc-core doubtful_numbers        # un seul test (filtre par nom)
cargo test -- --ignored                        # test sur la vraie API tarkov.dev
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo build --target x86_64-pc-windows-gnu     # compilation croisée Windows
cargo run --release -p tpc-core --example robustness -- <dossier-cache>
```

`robustness` télécharge le vrai catalogue et compte les résultats justes, douteux et faux : le relancer après toute modification de `matcher.rs`.

## Architecture

Chaîne visée : capture → repérage de la loupe (`assets/anchor.png`) → OCR du titre → `Matcher` → overlay. Seul `crates/core` (`tpc-core`) existe ; il ne doit dépendre ni de Windows ni de l'interface.

- **Données** : `json.tarkov.dev/{regular|pve}/{items|items_fr|items_en|traders}`. Dans `items`, `name` est une clé de traduction à résoudre dans `items_<langue>`. L'ancienne API GraphQL répond 410.
- **`catalog::load`** : requêtes conditionnelles (ETag), cache remplacé seulement une fois le catalogue entier validé, repli sur le cache avec `stale = true` si l'API échoue. Les objets sont décodés un par un : un format inattendu est compté dans `skipped` sans bloquer les autres.
- **Prix** : comparer les marchands avec `price_rub`, jamais `price` (Peacekeeper paie en dollars).
- **`Matcher`** : beaucoup de noms ne diffèrent que par un chiffre (« 20 coups » / « 30 coups ») et certains objets sont homonymes. Il renvoie donc `Ambiguous` en cas de doute. Ne pas revenir à une recherche par sous-chaîne, cause des erreurs de la v1.

## Décisions

- OCR : PP-OCRv6 small (ONNX, Apache-2.0), sur l'image non binarisée. Essayer `rten` d'abord, sinon `ort`.
- L'outil lit seulement l'écran : pas de lecture mémoire, d'injection ni de touche ou clic simulé (risque BattlEye).
- `legacy/csharp` est une référence, à supprimer quand la version Rust sera validée en jeu. `legacy/csharp/build.yml` est son ancien workflow, volontairement inactif.
- `captures/` contient des captures du jeu, ignorées par git car potentiellement privées.

## Git

`origin` est le Forgejo privé, `github` le dépôt public : ne rien pousser sur `github` sans demande explicite.
