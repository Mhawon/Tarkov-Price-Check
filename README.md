# Tarkov Price Check

Outil Windows qui lit à l'écran le titre de la fenêtre d'inspection d'un objet
d'*Escape from Tarkov* et affiche son prix (meilleur marchand et marché aux puces).

![Overlay de la v1](docs/images/overlay.png)

## Version 2 (Rust)

La v2 est une réécriture complète en Rust, testée en jeu sous Windows. Elle remplace la v1.0.0
(C#/WPF), qui ne peut plus afficher de prix : l'API GraphQL de tarkov.dev dont elle dépendait est
fermée. Le code C# reste consultable dans l'historique git (tag `v1.0.0`).

## Utilisation

1. Lancer `tarkov-price-check.exe` (un seul fichier, rien à installer).
2. Choisir **PvP ou PvE** et la langue du jeu.
3. Mettre Tarkov en plein écran fenêtré, puis inspecter un objet : les prix s'affichent seuls.
   `F2` relance une lecture à la demande.

L'overlay montre l'icône de l'objet, le meilleur marchand, le prix du marché et son minimum et
maximum sur 24, 48 et 72 h. La punaise le garde affiché après la fermeture de la fenêtre
d'inspection ; le ✕ le ferme.

Réglages et cache : `%LOCALAPPDATA%\TarkovPriceCheck`.

## Organisation

| Dossier | Contenu |
|---|---|
| `crates/core` | Prix et recherche d'objets, sans dépendance à Windows |
| `crates/vision` | Repérage de la fenêtre d'inspection et lecture du titre |
| `crates/app` | Application : capture, overlay, réglages |
| `assets` | Icône, portraits des marchands, modèle OCR |
| `docs/images` | Captures de la v1 |

## Développement

```sh
cargo test --release             # tests hors ligne
cargo test -p tpc-core -- --ignored   # test avec la vraie API
cargo run --release -p tpc-core --example robustness -- /tmp/tpc-cache
cargo build --release -p tpc-app --target x86_64-pc-windows-gnu   # .exe depuis Linux (mingw-w64)
```

La CI (`.forgejo/workflows/ci.yml`) vérifie format, clippy et tests à chaque push. Pousser un tag
`v*` compile le `.exe` et le joint à une release (pré-release si le tag contient un tiret).
Pour ce `.exe`, la CI télécharge toutes les icônes d'objets et les intègre (`TPC_ICON_PACK`) ;
sans pack, l'appli les télécharge à la demande.

## Avertissement

L'outil se limite à lire l'écran : il n'accède pas à la mémoire du jeu, n'injecte rien et ne
simule aucune touche. Battlestate Games ne l'a pas pour autant autorisé : son usage reste à
vos risques.

Modèle OCR : [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) de PaddlePaddle, licence Apache 2.0.
Prix fournis par [tarkov.dev](https://tarkov.dev). Licence MIT.
