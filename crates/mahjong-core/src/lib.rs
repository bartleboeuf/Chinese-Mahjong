pub mod config;
pub mod engine;
pub mod error;
pub mod hand;
pub mod rules;
pub mod scoring;
pub mod setup;
pub mod state;
pub mod tile;

pub use config::{DealingMode, GameConfig, ScoringMode, TieBreaker, WallDrawDirection};
pub use engine::apply;
pub use error::RuleError;
pub use hand::{
    HandDecomposition, SpecialHandKind, decompose_winning_hand, estimate_shanten, winning_waits,
};
pub use rules::{
    can_declare_self_draw, eligible_claims_for_discard, legal_added_kongs, legal_concealed_kongs,
};
pub use scoring::score_winning_hand;
pub use setup::{new_match, start_hand_immediately};
pub use state::{
    ClaimDecision, ClaimOption, FanItem, GameEvent, GamePhase, GameState, HandOutcome, Meld,
    PlayerCommand, PlayerState, ScoreBreakdown, Seat, SimpleRng, TurnAction, WallState, WinInfo,
};
pub use tile::{
    Dragon, HandCounts, NUM_TILE_KINDS, Suit, Tile, TileKind, Wind, build_deck, counts_from_tiles,
};
