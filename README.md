# Chinese Mahjong

4-player Chinese Mahjong desktop game built in Rust with [Rune](https://github.com/anomalyco/rune). Compiles into a single self-contained binary with zero runtime external assets (tile faces are rendered procedurally via GPU vector shapes).

## Logo

![Chinese Mahjong Logo](chinese_majhong.png)

- **Centerpiece:** A stylized ivory and jade-green Mahjong tile featuring the **Red Dragon (中)** character—one of the core honor tiles in traditional Chinese Mahjong.
- **Border & Accents:** A symmetrical gold ring incorporating traditional endless-knot patterns and four **coin indicators**, referencing the classic directional markers used in tabletop play.
- **Color Palette:**
  - **Jade Green & Ivory:** Inspired by traditional Mahjong tiles and tabletop surfaces.
  - **Crimson Red:** Highlights the Red Dragon motif for instant recognizability.
  - **Gold:** Adds a classic, ornamental frame.
- **Format:** The 1:1 PNG is embedded and scaled in the menu and About dialog; a multi-resolution `.ico` is embedded in Windows executables.

## Build & Run

Requires Rust (`x86_64-pc-windows-msvc`) and Visual Studio C++ Build Tools.

```bat
:: Run tests (rules, scoring, AI soak)
cargo test --workspace

:: Run debug build
cargo run -p mahjong-app

:: Build self-contained release binary
cargo build --release -p mahjong-app
```

Output binary: `target/release/chinese-mahjong.exe` (Windows).

Release builds use ThinLTO, a single codegen unit, and symbol stripping to improve optimization and reduce executable size.

> **Windows PATH note**: If GNU coreutils `link.exe` shadows MSVC's `link.exe`, run from a **Developer Command Prompt for VS** or call `vcvars64.bat` first.

## Headless Snapshots

Debug builds include Rune's headless CLI (`--snap`, `--tree`) to render scenes directly to PNG without opening a window:

```bat
cargo run -p mahjong-app -- --snap menu.png
cargo run -p mahjong-app -- --scene about --snap about.png
cargo run -p mahjong-app -- --scene table --snap table.png
cargo run -p mahjong-app -- --scene guide --snap guide.png
```

## Controls

- **Select tile**: click once (lifts and highlights).
- **Discard tile**: click the selected tile again, or click **Discard Selected**.
- **Sort hand**: click **Sort Hand**.
- **Claims & winning**: action bar appears automatically when `Mahjong`, `Kong`, `Pung`, `Chow`, or `Pass` is legal.
- **Guide**: click **Guide** in the top bar or **Rules & Scoring** in the menu for the full how-to-play manual and fan chart.
- **About & Exit**: use **About** for version, author, and license details, or **Exit Game** to close the app.

## Match Options (Main Menu)

| Toggle | Default | Alternative |
| :--- | :--- | :--- |
| Tile set | `144` (with Flowers & Seasons) | `136` (no Flowers/Seasons) |
| Minimum fan | `0` (casual / Chicken Hand allowed) | `8` (Chinese Official minimum) |
| AI difficulty | `Standard` | `Easy` |
| Setup flow | `Quick Deal` (skip dice rolls) | `Dice Rolls` (dealer + wall break) |
| Wait hints | `On` (shows tenpai waits at 13 tiles) | `Off` |
| Corner labels | `On` (`1D`, `5B`, `9C`, `E`, `R`, `F1`) | `Off` |

## Documentation

- [architecture.md](docs/architecture.md) — crates, state machine, AI, and Rune rendering.
- [rules.md](docs/rules.md) — ruleset, scoring table, and config defaults.
