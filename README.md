# Tarkov Price Check v1.0.0

Tarkov Price Check is a lightweight and powerful tool designed to instantly retrieve item values in *Escape From Tarkov*. Unlike other tools (such as RAT Scanner) that rely on image recognition of item icons, this tool uses **OCR (Optical Character Recognition)** on the title of the item's inspection window.

## 📸 Overview

| Main Menu | In-Game Overlay | Settings & Calibration |
|:---:|:---:|:---:|
| ![Main](main.png) | ![Overlay](overlay.png) | ![Settings](settings.png) |

## 🚀 Features

*   **Exceptional Speed**: Detection and price retrieval in less than a second.
*   **OCR Approach**: Reads the item name directly from the inspection window (Magnifying glass). This avoids detection errors on item icons that look similar.
*   **Auto-Scan**: An automatic mode that regularly scans your screen to detect when an inspection window is opened.
*   **Multilingual**: Full support for French and English (both OCR and API data). **Note**: The language selected in the application settings must match your in-game language for the search to work correctly.
*   **Discreet Overlay**: Displays the best trader price (with portrait) and Flea Market price directly on your screen.
*   **Persistent**: Your settings (Hotkey, Language, Speed, Calibration) are automatically saved.

## 🛠️ Calibration & Fine-Tuning

The software includes an advanced calibration system to adapt to all resolutions and graphical settings:

1.  **Anchor**: The software looks for a small reference image (`anchor.png`) to locate the title. By default, this is the magnifying glass icon at the top-left of the inspection window.
2.  **Threshold (Binarization)**: Adjusts the sensitivity to separate text from the dark/gray background.
3.  **Scale Factor (Zoom)**: Improves OCR accuracy by virtually enlarging the reading area.
4.  **Scan Width**: Defines the width of the reading area (useful for very long item names).

## ⌨️ Usage

*   **Manual Scan**: Press your hotkey (default is **F2**) when an item's inspection window is open.
*   **Auto-Scan**: Activate the "AUTO-SCAN" toggle button to let the tool work in the background while you play.
*   **Settings**: Click the gear icon to change the language, hotkey, or fine-tune the OCR settings.

## 📥 Installation

1.  Download the latest version.
2.  Ensure the `tessdata` folder and `images` folder are present next to the executable `Tarkov Price Check.exe`.
3.  Launch the application.
4.  **Important**: If the OCR doesn't detect anything, verify that your `anchor.png` matches the visual element in your game (crop a small screenshot of the magnifying glass if necessary).
5.  **Important**: Ensure that the language set in the application's settings is the same as the one you use in *Escape From Tarkov*.

## ⚖️ Legal Note
This tool is an external visual aid utility. It does not inject code into the game or modify any *Escape From Tarkov* files. However, as with any third-party tool, use it at your own risk.

---
*Price data provided by tarkov.dev*