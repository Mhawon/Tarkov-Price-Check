# Tarkov Price Check

**English** · [Français](README.fr.md)

Inspect an item in *Escape from Tarkov* and its price shows up next to it: best trader, flea
market price and the flea market low and high over the last 24, 48 and 72 hours. PvP and PvE.

![Overlay next to an inspected item](docs/images/overlay.png)

The tool reads the item's name from the screen. It does not touch the game: no memory reading,
no injection, no simulated input.

## Download

Get `tarkov-price-check.exe` from the [latest release](../../releases/latest). It is a single
file: nothing to install, no extra DLL. 64-bit Windows (tested on Windows 11).

The executable is not signed, so Windows SmartScreen may warn you the first time: click
**More info**, then **Run anyway**.

## Getting started

1. Run `tarkov-price-check.exe`.
2. Pick **PvP or PvE**. There is no default: flea prices differ by more than 20 % between the two
   modes for most items. The mode is always shown on the overlay.
3. Pick your **game language** (English or French), and the game screen if you have several.
4. Run Tarkov in **borderless windowed** mode, then inspect an item. The price appears on its own
   and goes away when you close the inspection window.

![Settings window](docs/images/settings.png)

## The overlay

- **Trader**: the trader who pays the most. Offers in dollars or euros are compared at their
  value in roubles.
- **Flea market**: lowest current offer, 24 h average, and price per inventory slot for items
  bigger than one slot.
- **24 h / 48 h / 72 h**: lowest offer and highest average price seen on the flea market over
  each period. tarkov.dev does not publish the highest offer, so "max" is the highest average,
  which also keeps silly offers out.
- **Several possible items**: when the name is not clear enough (many items only differ by a
  number), all candidates are listed rather than guessing.
- **Pin** (pushpin button): keeps the price on screen after you close the inspection window.
  Inspecting another item replaces it. **✕** closes the overlay and removes the pin.
- **Move** it by dragging. Do not put it over the inspection window's title: the tool needs to
  read it.
- **Lock overlay** (settings): mouse clicks go through it, and it can no longer be moved.

## Settings

| Setting | What it does |
|---|---|
| PvP / PvE | Prices of which game mode |
| Auto-scan | Looks for an inspection window on its own. Turned off, press the hotkey instead |
| Manual scan | Hotkey for a scan on demand (`F2` by default) |
| Game language | Language of the item names in game |
| Speed | How often auto-scan looks at the screen |
| Game screen | Screen to read, when you have more than one |

Settings and cache are stored in `%LOCALAPPDATA%\TarkovPriceCheck`.

## FAQ

**Can I get banned?**
The tool only takes screenshots, like streaming software does. It does not read the game's
memory, inject anything or send keys. Battlestate Games has never approved this kind of tool,
though: use it at your own risk.

**Which resolutions work?**
The inspection window is found by its colours and shape, and all measurements scale with its
size, so any resolution should work. Tested at 3440×1440 and on smaller images. HDR, NVIDIA
filters and ReShade are not tested and may prevent detection.

**An item is not recognised, or the wrong one shows up.**
Check that the game language setting matches the game, and that nothing covers the title of
the inspection window. If it still fails, please open an issue with a screenshot.

**Where do prices come from?**
From [tarkov.dev](https://tarkov.dev), refreshed every 15 minutes. Item icons ship inside the
executable; items added later are downloaded once and kept in the cache.

## What's new in version 2

Version 2 is a full rewrite in Rust. Version 1 (C#) can no longer show prices: the tarkov.dev
API it used has been shut down.

- New text recognition (PP-OCRv6): far fewer misread names.
- New way of finding the inspection window, independent of the resolution.
- PvE prices, item icons, flea market low and high over 24/48/72 h, pin.
- Doubtful names now list all candidates instead of showing a wrong price.

## Building from source

Requires Rust (stable). The Windows executable can be cross-compiled from Linux with mingw-w64.

```sh
cargo test --release                                                # tests
cargo build --release -p tpc-app --target x86_64-pc-windows-gnu    # Windows .exe
cargo run --release -p tpc-core --example icon_pack -- icons.pack  # item icons (~16 MB)
TPC_ICON_PACK=icons.pack cargo build --release -p tpc-app --target x86_64-pc-windows-gnu
```

| Folder | Content |
|---|---|
| `crates/core` | Prices, price history, item name matching (no Windows dependency) |
| `crates/vision` | Finding the inspection window and reading its title |
| `crates/app` | Windows app: screen capture, overlay, settings |
| `assets` | App icon, trader portraits, OCR model, font |

## Credits

- Prices, item data and icons: [tarkov.dev](https://tarkov.dev).
- Text recognition: [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx)
  by PaddlePaddle, run with [rten](https://github.com/robertknight/rten).
- Third-party licences: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Not affiliated with or endorsed by Battlestate Games. *Escape from Tarkov*, item names, item
images and trader portraits are the property of Battlestate Games.

Code under the [MIT licence](LICENSE).
