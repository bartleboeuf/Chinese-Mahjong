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
| `config.rs` | `GameConfig` flags (`include_flowers`, `min_fan`, `scoring_mode`, `strict_all_chows`, `dead_wall_min_reserve`, `dealing_mode`, `tie_breaker`) |
| `state.rs` | `Seat(0..4)`, `Meld`, `WallState`, `GamePhase`, `PlayerCommand`, `GameEvent`, conservation helpers |
| `setup.rs` | Match init, dice rolls, wall break math, 4-tile dealing, Flower/Season replacement, dealer rotation |
| `hand.rs` | Multi-decomposition `4 melds + pair` solver, special hands, `winning_waits()`, `estimate_shanten()` |
| `scoring.rs` | Pattern evaluation (88 → 0 fan), exclusion rules, flower bonus / 0-flower compensation, payouts |
| `rules.rs` | Legal concealed/added kongs, self-draw checks, discard claim eligibility |
| `engine.rs` | Single reducer `apply(&mut GameState, PlayerCommand) -> Result<Vec<GameEvent>, RuleError>` |

### State Machine

`DealerSelection` → `WallBreak` → `AwaitingTurn` ⇄ `AwaitingClaims` → `HandOver` → `MatchOver`

`Quick Deal` jumps straight into `AwaitingTurn` via `PlayerCommand::StartHand`.

### Invariants

Verified by automated match soak tests:
- `GameState::total_tile_count()` always equals `144` (or `136`).
- `GameState::total_bankroll()` always equals `4 × starting_bankroll`.
- Every `HandOutcome::Win` has `deltas.iter().sum() == 0`.

## `mahjong-ai`

`HeuristicBot` implements `BotPolicy` with two levels:
- **Easy**: minimizes shanten with light duplicate weighting; claims Mahjong, Kong, and Pung opportunistically.
- **Standard**: adds neighbor/shape connectivity, suit flush bias, seat/round wind weighting, basic discard safety from visible tiles, and shanten-gated Chow/Pung/Kong claims.

## `mahjong-app`

- **Binary name**: `chinese-mahjong` (self-contained; no external sprites or fonts bundled).
- **Procedural tiles** (`src/tiles.rs`): all 42 faces (Dots, Bams, Craks, Winds, Dragons, Flowers, Seasons) and tile backs rendered via `rune::Shape` GPU vectors + text glyphs.
- **Turn pacing** (`src/controller.rs`): `AppSpec::poll` advances AI seats after ~0.30–0.45 s delays without blocking UI frames.
- **UI views** (`src/views/`): `menu.rs`, `table.rs`, `scoring.rs`, `guide.rs`, `widgets.rs`.
