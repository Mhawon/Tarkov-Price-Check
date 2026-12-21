# Tarkov Price Check

Outil Windows qui lit à l'écran le titre de la fenêtre d'inspection d'un objet
d'*Escape from Tarkov* et affiche son prix (meilleur marchand et marché aux puces).

![Overlay de la v1](docs/images/overlay.png)

## État : réécriture en Rust en cours

**Il n'y a pas encore d'application utilisable sur cette branche.** La v1.0.0 (C#) ne peut
plus afficher de prix : l'API GraphQL de tarkov.dev dont elle dépend est fermée.

- [x] Cœur : API JSON de tarkov.dev, cache disque, recherche de noms
- [x] Détection de la fenêtre d'inspection et OCR (PP-OCRv6 small)
- [ ] Capture d'écran et interface : overlay, raccourci, auto-scan, réglages
- [ ] Version Windows et CI

## Organisation

| Dossier | Contenu |
|---|---|
| `crates/core` | Prix et recherche d'objets, sans dépendance à Windows |
| `crates/vision` | Repérage de la fenêtre d'inspection et lecture du titre |
| `assets` | Icône, portraits des marchands, modèle OCR |
| `docs/images` | Captures de la v1 |
| `legacy/csharp` | Ancienne version C#/WPF, gardée comme référence |

## Développement

```sh
cargo test --release             # tests hors ligne
cargo test -p tpc-core -- --ignored   # test avec la vraie API
cargo run --release -p tpc-core --example robustness -- /tmp/tpc-cache
```

## Avertissement

L'outil se limite à lire l'écran : il n'accède pas à la mémoire du jeu, n'injecte rien et ne
simule aucune touche. Battlestate Games ne l'a pas pour autant autorisé : son usage reste à
vos risques.

Modèle OCR : [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) de PaddlePaddle, licence Apache 2.0.
Prix fournis par [tarkov.dev](https://tarkov.dev). Licence MIT.
