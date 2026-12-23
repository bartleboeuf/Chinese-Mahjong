pub mod bot;
pub mod heuristics;

pub use bot::{BotPolicy, HeuristicBot};
pub use heuristics::{Difficulty, discard_value, visible_tile_counts};
