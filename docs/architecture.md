# Architecture

Three-crate Cargo workspace separating deterministic rules from AI and GUI:

```text
crates/
├── mahjong-core/   Pure std-only rules engine, hand solver, scorer, RNG
├── mahjong-ai/     Heuristic opponents (Easy / Standard)
└── mahjong-app/    Rune GUI, procedural vector tiles, pacing controller
```

## `mahjong-core`

Zero external dependencies. All randomness uses a seedable `SimpleRng` (`xorshift64*`).

| Module | Responsibility |
| :--- | :--- |
| `tile.rs` | `Suit`, `Wind`, `Dragon`, `TileKind`, `Tile` (`id: 0..144`), `HandCounts = [u8; 34]`, deck builder |
| `config.rs` | `GameConfig` flags: `include_flowers`, `min_fan`, `scoring_mode`, `strict_all_chows`, `dead_wall_min_reserve`, `wall_draw_direction` (defined, not yet applied), `dealing_mode`, `tie_breaker`, `starting_bankroll`, `points_per_fan`, `chicken_hand_base_points`, `total_rounds`, `skip_seating_and_dealer_roll`, `enable_guo_shui`, `enable_robbing_kong` |
| `state.rs` | `Seat(0..4)`, `Meld`, `WallState`, `GamePhase`, `PlayerCommand`, `GameEvent`, conservation helpers |
| `setup.rs` | Match init, dice rolls, wall break math, 4-tile dealing, Flower/Season replacement, dealer rotation |
| `hand.rs` | Multi-decomposition `4 melds + pair` solver, special hands, `winning_waits()`, `estimate_shanten()` |
| `scoring.rs` | Pattern evaluation (88 → 0 fan), exclusion rules, flower bonus / 0-flower compensation, payouts |
| `rules.rs` | Legal concealed/added kongs, self-draw checks, discard and robbing-the-kong claim eligibility, Guo Shui gating |
| `engine.rs` | Single reducer `apply(&mut GameState, PlayerCommand) -> Result<Vec<GameEvent>, RuleError>`; resolves claim windows by priority (Mahjong > Pung/Kong > Chow) |

### State Machine

`DealerSelection` → `WallBreak` → `AwaitingTurn` ⇄ `AwaitingClaims` → `HandOver` → `WallBreak` (next hand) → … → `MatchOver`

- `DealerSelection` is skipped when `skip_seating_and_dealer_roll` is set.
- `AwaitingClaims` also opens after an Added Kong when `enable_robbing_kong` is on and another seat can win on the upgraded tile.
- A Pung or Chow claim moves the claimant straight to `AwaitingTurn` without a draw.
- `HandOver` moves to `MatchOver` once `total_rounds` wind rounds are complete.

`Quick Deal` jumps straight into a dealt hand via `PlayerCommand::StartHand`.

### Invariants

Checked at every step of the bot-vs-bot soak test (`crates/mahjong-ai/tests/ai_soak.rs`):
- `GameState::total_tile_count()` always equals `144` (or `136`).
- `GameState::total_bankroll()` stays constant (`4 × starting_bankroll` at match start).
- Every `HandOutcome::Win` has `deltas.iter().sum() == 0`.

Rule-specific behaviour (scoring, Guo Shui, robbing the kong) is covered by `crates/mahjong-core/tests/`.

## `mahjong-ai`

`HeuristicBot` implements `BotPolicy` with two levels:
- **Easy**: minimizes shanten with light duplicate weighting; always claims Mahjong, takes Pungs and Exposed Kongs without a shanten check, and declares Concealed Kongs.
- **Standard**: adds neighbor/shape connectivity, suit flush bias, seat/round wind weighting, and discard safety from visible tiles (`visible_tile_counts`). Chows and Pungs are claimed only when they reduce shanten; Exposed Kongs are always taken; Added Kongs are declared while the wall has more than 2 tiles.

## `mahjong-app`

- **Binary name**: `chinese-mahjong`. Assets are embedded at build time: background music `resources/Bamboo_and_Jade.mp3` (`src/music.rs`), logo `chinese_majhong.png` (`src/logo.rs`); app icons `resources/chinese-mahjong.ico` and `.icns`.
- **Procedural tiles** (`src/tiles.rs`): all 42 faces (Dots, Bams, Craks, Winds, Dragons, Flowers, Seasons) and tile backs rendered via `rune::Shape` GPU vectors + text glyphs. No tile sprite sheets.
- **Turn pacing** (`src/controller.rs`, driven by `poll` in `src/main.rs`): AI seats act after ~0.30–0.45 s delays without blocking UI frames.
- **UI views** (`src/views/`): `menu.rs`, `table.rs`, `scoring.rs`, `guide.rs`, `about.rs`, `widgets.rs`.
- **Localization** (`src/i18n.rs`): English, French, and Chinese strings.
