# Tarkov Price Check

Outil Windows qui lit à l'écran le titre de la fenêtre d'inspection d'un objet
d'*Escape from Tarkov* et affiche son prix (meilleur marchand et marché aux puces).

![Overlay de la v1](docs/images/overlay.png)

## État : réécriture en Rust en cours

La version Rust est une **alpha, pas encore validée en jeu**. La v1.0.0 (C#) ne peut plus afficher
de prix : l'API GraphQL de tarkov.dev dont elle dépend est fermée.

- [x] Cœur : API JSON de tarkov.dev, cache disque, recherche de noms
- [x] Détection de la fenêtre d'inspection et OCR (PP-OCRv6 small)
- [x] Application : overlay, raccourci, auto-scan, prix PvP et PvE
- [ ] Validation en jeu
- [ ] CI et suppression de l'ancienne version

## Utilisation

1. Lancer `tarkov-price-check.exe` (un seul fichier, rien à installer).
2. Choisir **PvP ou PvE** et la langue du jeu.
3. Mettre Tarkov en plein écran fenêtré, puis inspecter un objet : les prix s'affichent seuls.
   `F2` relance une lecture à la demande.

Réglages et cache : `%LOCALAPPDATA%\TarkovPriceCheck`.

## Organisation

| Dossier | Contenu |
|---|---|
| `crates/core` | Prix et recherche d'objets, sans dépendance à Windows |
| `crates/vision` | Repérage de la fenêtre d'inspection et lecture du titre |
| `crates/app` | Application : capture, overlay, réglages |
| `assets` | Icône, portraits des marchands, modèle OCR |
| `docs/images` | Captures de la v1 |
| `legacy/csharp` | Ancienne version C#/WPF, gardée comme référence |

## Développement

```sh
cargo test --release             # tests hors ligne
cargo test -p tpc-core -- --ignored   # test avec la vraie API
cargo run --release -p tpc-core --example robustness -- /tmp/tpc-cache
cargo build --release -p tpc-app --target x86_64-pc-windows-gnu   # .exe depuis Linux (mingw-w64)
```

## Avertissement

L'outil se limite à lire l'écran : il n'accède pas à la mémoire du jeu, n'injecte rien et ne
simule aucune touche. Battlestate Games ne l'a pas pour autant autorisé : son usage reste à
vos risques.

Modèle OCR : [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) de PaddlePaddle, licence Apache 2.0.
Prix fournis par [tarkov.dev](https://tarkov.dev). Licence MIT.
