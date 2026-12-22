# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Outil Windows de prix pour Escape from Tarkov, réécrit de C#/WPF en Rust (v2, validée en jeu sous Windows). La v1 C# n'existe plus que dans l'historique git (tag `v1.0.0`).

## Commandes

```sh
cargo test --release                           # tests hors ligne (l'OCR est lent en debug)
cargo test -p tpc-core doubtful_numbers        # un seul test (filtre par nom)
cargo test -p tpc-core -- --ignored            # test sur la vraie API tarkov.dev
cargo test --release -p tpc-vision --test captures -- --ignored --nocapture   # vraies captures (dossier local captures/)
cargo run --release -p tpc-vision --example inspect -- captures/*.png          # barres de titre trouvées
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo build --release -p tpc-app --target x86_64-pc-windows-gnu   # .exe Windows depuis Linux
TPC_DIR=<dossier> TPC_CAPTURE=<image.png> cargo run --release -p tpc-app   # appli sous Linux, image à la place de l'écran
cargo run --release -p tpc-core --example robustness -- <dossier-cache>
cargo run --release -p tpc-core --example icon_pack -- <sortie>   # pack d'icônes (~16 Mo, ~10 min)
TPC_ICON_PACK=<pack> cargo build --release -p tpc-app              # .exe avec les icônes intégrées
```

`robustness` télécharge le vrai catalogue et compte les résultats justes, douteux et faux : le relancer après toute modification de `matcher.rs`.

## Architecture

Chaîne visée : capture → `find_title_bars` → `Reader::read` → `Matcher::find` → overlay. `crates/core` (`tpc-core`, données) et `crates/vision` (`tpc-vision`, image) ne doivent dépendre ni de Windows ni de l'interface ; `crates/app` (`tpc-app`) contient tout ce qui est propre au système.

- **Données** : `json.tarkov.dev/{regular|pve}/{items|items_fr|items_en|traders}`. Dans `items`, `name` est une clé de traduction à résoudre dans `items_<langue>`. L'ancienne API GraphQL répond 410.
- **`catalog::load`** : requêtes conditionnelles (ETag), cache remplacé seulement une fois le catalogue entier validé, repli sur le cache avec `stale = true` si l'API échoue. Les objets sont décodés un par un : un format inattendu est compté dans `skipped` sans bloquer les autres.
- **Prix** : comparer les marchands avec `price_rub`, jamais `price` (Peacekeeper paie en dollars).
- **Historique** (`history.rs`) : `json.tarkov.dev/{mode}/prices/{id}`, un relevé toutes les ~2 h avec l'offre la plus basse et le prix moyen (pas l'offre la plus haute : le max est le plus haut prix moyen). Le prix actuel du catalogue est compté dans chaque période, car il est souvent plus récent que le dernier relevé.
- **Icônes** (`icons.rs`) : pack intégré au `.exe` par `build.rs` si `TPC_ICON_PACK` est défini (seulement en CI, sur tag), sinon téléchargement à la demande depuis assets.tarkov.dev et cache dans `cache/icons`. Ordre de recherche : pack, disque, réseau.
- **`Matcher`** : beaucoup de noms ne diffèrent que par un chiffre (« 20 coups » / « 30 coups ») et certains objets sont homonymes. Il renvoie donc `Ambiguous` en cas de doute. Ne pas revenir à une recherche par sous-chaîne, cause des erreurs de la v1.

- **Détection** (`detect.rs`) : la barre de titre est une bande de couleur exacte RGB (25,27,27) terminée par une croix rouge ; les conteneurs sont en (34,35,36). Toutes les mesures sont relatives à la hauteur de la bande, pour rester indépendant de la résolution. La recherche de la loupe par image (méthode de la v1) a été abandonnée : d'autres loupes à l'écran ressemblent plus au modèle que la bonne. Non testé avec HDR ou filtres de couleur.
- **Plusieurs fenêtres** : `find_title_bars` renvoie la plus basse d'abord, car c'est celle du premier plan quand deux fenêtres se chevauchent.
- **OCR** : le modèle prend du BGR sur 48 px de haut, sans binarisation. `TitleImage` est comparable, pour ne relancer l'OCR que si le titre change.

- **Application** : `engine.rs` fait tout le travail dans un fil séparé et publie une `View` ; les téléchargements d'icônes et d'historique passent par des `Request` lancées dans des fils courts ; `ui.rs` et `overlay.rs` ne font qu'afficher et envoyer des `Command`. Changer de mode ou de langue vide les données aussitôt, pour ne jamais montrer un prix de l'autre mode.
- **PvP/PvE** : 71 % des prix du marché diffèrent de plus de 20 %. Le mode n'a donc pas de valeur par défaut et s'affiche sur l'overlay.
- **Overlay** : quand il n'y a rien à montrer, il se masque lui-même (une fenêtre de 1 pixel garde l'ombre de Windows, une fenêtre hors écran n'est plus redessinée). Une fenêtre masquée ne lance plus son code : c'est `App::logic` de la fenêtre principale, exécuté même quand elle est réduite, qui la réaffiche (`Overlay::reveal`).
- **Épingle** : garde le dernier prix affiché quand la fenêtre d'inspection se ferme ; un nouvel objet le remplace, les messages non. Le ✕ retire l'épingle.

## Décisions

- OCR : PP-OCRv6 small (ONNX, Apache-2.0) avec `rten`, en pur Rust, donc sans DLL à livrer.
- L'outil lit seulement l'écran : pas de lecture mémoire, d'injection ni de touche ou clic simulé (risque BattlEye). Ne pas chercher non plus la fenêtre ou le processus du jeu, ni cacher l'overlay des captures (`WDA_EXCLUDEFROMCAPTURE`).
- CI : `.forgejo/workflows/ci.yml` (fmt, clippy, tests ; sur tag `v*`, `.exe` joint à une release Forgejo).
- `captures/` contient des captures du jeu, ignorées par git car potentiellement privées.
- Documentation publique en anglais (`README.md`), traduite dans `README.fr.md` : garder les deux à jour. Les images de `docs/images` sont recadrées pour ne montrer ni inventaire, ni argent, ni pseudo.

## Git

`origin` est le Forgejo privé, `github` le dépôt public : ne rien pousser sur `github` sans demande explicite.
