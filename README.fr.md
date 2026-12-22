# Tarkov Price Check

[English](README.md) · **Français**

Inspectez un objet dans *Escape from Tarkov* et son prix s'affiche à côté : meilleur marchand,
prix du marché aux puces, et minimum et maximum du marché sur les dernières 24, 48 et 72 heures.
PvP et PvE.

![Overlay à côté d'un objet inspecté](docs/images/overlay.png)

L'outil lit le nom de l'objet à l'écran. Il ne touche pas au jeu : pas de lecture mémoire,
pas d'injection, pas de touche simulée.

## Téléchargement

Prenez `tarkov-price-check.exe` dans la [dernière version](../../releases/latest). Un seul
fichier : rien à installer, aucune DLL. Windows 64 bits (testé sous Windows 11).

L'exécutable n'est pas signé : la première fois, Windows SmartScreen peut afficher une alerte.
Cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.

## Premiers pas

1. Lancez `tarkov-price-check.exe`.
2. Choisissez **PvP ou PvE**. Il n'y a pas de choix par défaut : pour la plupart des objets, le
   prix du marché diffère de plus de 20 % entre les deux modes. Le mode reste affiché sur l'overlay.
3. Choisissez la **langue du jeu** (français ou anglais), et l'écran du jeu si vous en avez plusieurs.
4. Lancez Tarkov en **plein écran fenêtré**, puis inspectez un objet. Le prix s'affiche tout seul
   et disparaît à la fermeture de la fenêtre d'inspection.

![Fenêtre de réglages](docs/images/settings.png)

## L'overlay

- **Marchand** : celui qui paie le plus. Les offres en dollars ou en euros sont comparées à leur
  valeur en roubles.
- **Marché** : offre la plus basse du moment, moyenne sur 24 h, et prix par case pour les objets
  de plus d'une case.
- **24 h / 48 h / 72 h** : offre la plus basse et prix moyen le plus haut relevés sur le marché
  pendant chaque période. tarkov.dev ne publie pas l'offre la plus haute : le « max » est donc le
  plus haut prix moyen, ce qui écarte aussi les offres absurdes.
- **Plusieurs objets possibles** : quand le nom n'est pas assez net (beaucoup d'objets ne
  diffèrent que par un chiffre), tous les candidats sont listés plutôt que d'en deviner un.
- **Punaise** : garde le prix affiché après la fermeture de la fenêtre d'inspection. Inspecter
  un autre objet le remplace. Le **✕** ferme l'overlay et retire la punaise.
- **Déplacez-le** en le faisant glisser. Ne le posez pas sur le titre de la fenêtre d'inspection :
  l'outil a besoin de le lire.
- **Verrouiller l'overlay** (réglages) : les clics passent au travers, et il ne se déplace plus.

## Réglages

| Réglage | Rôle |
|---|---|
| PvP / PvE | Prix de quel mode de jeu |
| Auto-scan | Cherche tout seul une fenêtre d'inspection. Désactivé, utilisez le raccourci |
| Scan manuel | Raccourci pour lire l'écran à la demande (`F2` par défaut) |
| Langue du jeu | Langue des noms d'objets dans le jeu |
| Vitesse | Fréquence à laquelle l'auto-scan regarde l'écran |
| Écran du jeu | Écran à lire, si vous en avez plusieurs |

Réglages et cache : `%LOCALAPPDATA%\TarkovPriceCheck`.

## Questions fréquentes

**Est-ce que je risque un ban ?**
L'outil se contente de capturer l'écran, comme un logiciel de streaming. Il ne lit pas la mémoire
du jeu, n'injecte rien et n'envoie aucune touche. Battlestate Games n'a pour autant jamais
autorisé ce genre d'outil : son usage reste à vos risques.

**Quelles résolutions fonctionnent ?**
La fenêtre d'inspection est repérée à ses couleurs et à sa forme, et toutes les mesures suivent
sa taille : toutes les résolutions devraient fonctionner. Testé en 3440×1440 et sur des images
plus petites. HDR, filtres NVIDIA et ReShade ne sont pas testés et peuvent empêcher la détection.

**Un objet n'est pas reconnu, ou le mauvais s'affiche.**
Vérifiez que la langue réglée est celle du jeu, et que rien ne cache le titre de la fenêtre
d'inspection. Si le problème persiste, ouvrez une issue avec une capture d'écran.

**D'où viennent les prix ?**
De [tarkov.dev](https://tarkov.dev), mis à jour toutes les 15 minutes. Les icônes d'objets sont
intégrées à l'exécutable ; celles des objets ajoutés depuis sont téléchargées une fois, puis
gardées en cache.

## Nouveautés de la version 2

La version 2 est une réécriture complète en Rust. La version 1 (C#) ne peut plus afficher de
prix : l'API tarkov.dev qu'elle utilisait a été fermée.

- Nouvelle reconnaissance de texte (PP-OCRv6) : beaucoup moins de noms mal lus.
- Nouvelle façon de trouver la fenêtre d'inspection, indépendante de la résolution.
- Prix PvE, icônes d'objets, minimum et maximum du marché sur 24/48/72 h, punaise.
- En cas de doute sur un nom, tous les candidats sont listés au lieu d'un prix faux.

## Compiler

Voir la section [Building from source](README.md#building-from-source) du README anglais.

## Crédits

- Prix, données et icônes d'objets : [tarkov.dev](https://tarkov.dev).
- Reconnaissance de texte : [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx)
  de PaddlePaddle, exécuté avec [rten](https://github.com/robertknight/rten).
- Licences tierces : voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Projet non affilié à Battlestate Games et non approuvé par elle. *Escape from Tarkov*, les noms
et images d'objets et les portraits des marchands appartiennent à Battlestate Games.

Code sous [licence MIT](LICENSE).
