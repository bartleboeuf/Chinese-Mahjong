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
- **Format:** The 1:1 PNG is embedded and scaled in the menu and About dialog; a multi-resolution `.ico` is embedded in Windows executables, and the macOS application bundle uses a `.icns` generated from the same artwork.

## Build & Run

### Windows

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

### macOS

Requires Rust 1.101.0 or later and the Xcode Command Line Tools (`xcode-select --install`). The packaging script can produce Apple Silicon, Intel, or universal builds; launching those bundles on each architecture has not yet been verified.

```sh
# Run tests (rules, scoring, AI soak)
cargo test --workspace

# Run debug build
cargo run -p mahjong-app

# Build self-contained release binary
cargo build --release -p mahjong-app
```

Output binary: `target/release/chinese-mahjong`.

#### Application bundle (.app)

`scripts/package-macos.sh` builds the release binary and packages it as `dist/macos/Chinese Mahjong.app`, with the macOS icon and a zipped copy for distribution:

```sh
# Native build for this Mac
scripts/package-macos.sh

# Universal build (Apple Silicon + Intel), as produced by CI
rustup target add aarch64-apple-darwin x86_64-apple-darwin
scripts/package-macos.sh --universal

# Launch the bundle
open "dist/macos/Chinese Mahjong.app"
```

The bundle is ad-hoc signed, not signed with an Apple Developer ID and not notarized. When it is downloaded from the internet, macOS Gatekeeper blocks it on the first launch. On macOS 15 Sequoia and later, Control-click or right-click and choosing **Open** no longer bypasses Gatekeeper. Try to open the app, dismiss the block, then go to **System Settings > Privacy & Security** and choose **Open Anyway**. On macOS 14 and earlier, you can instead Control-click or right-click the app and choose **Open**. From a terminal, you can remove the quarantine attribute, but only after you have confirmed that the download source is trusted:

```sh
xattr -dr com.apple.quarantine "Chinese Mahjong.app"
```

The macOS icon `crates/mahjong-app/resources/chinese-mahjong.icns` is already committed, so it does not need to be regenerated to build or run the app. If you do regenerate it, any recent Pillow release is sufficient; the command below does not pin a version. It is generated from the existing Windows icon and logo:

```sh
python3 -m pip install Pillow
python3 scripts/make-macos-icon.py
```

The [macOS app workflow](.github/workflows/macos-app.yml) builds the universal bundle on GitHub Actions and, when a release is published, attaches `Chinese-Mahjong-<version>-macos-universal.zip` to it.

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
