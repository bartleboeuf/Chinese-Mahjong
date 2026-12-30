#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ScoringMode {
    /// Applies MCR-style implied-pattern exclusions so big hands don't double-count sub-patterns.
    AdditiveWithExclusions,
    /// Sums every matched pattern naively.
    SimpleAdditive,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum WallDrawDirection {
    Clockwise,
    CounterClockwise,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum DealingMode {
    /// East takes 2 immediately, then S/W/N take 1 each.
    Fast,
    /// E/S/W/N take 1 each, then East takes a second tile.
    Alternating,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum TieBreaker {
    /// Closest player counter-clockwise from discarder wins simultaneous Mahjong.
    ClosestCounterClockwise,
    /// Allow multiple players to win off the same discard.
    AllowMultipleWinners,
}

#[derive(Clone, Debug)]
pub struct GameConfig {
    pub include_flowers: bool,
    pub min_fan: u32,
    pub scoring_mode: ScoringMode,
    pub strict_all_chows: bool,
    pub dead_wall_min_reserve: usize,
    pub wall_draw_direction: WallDrawDirection,
    pub dealing_mode: DealingMode,
    pub tie_breaker: TieBreaker,
    pub starting_bankroll: i32,
    pub points_per_fan: i32,
    pub chicken_hand_base_points: i32,
    pub total_rounds: u8,
    pub skip_seating_and_dealer_roll: bool,
    /// After passing a legal Mahjong claim, a player cannot win on any discard until their next draw.
    pub enable_guo_shui: bool,
    /// An Added Kong opens a claim window so other players can win on the upgraded tile.
    pub enable_robbing_kong: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            include_flowers: true,
            min_fan: 0,
            scoring_mode: ScoringMode::AdditiveWithExclusions,
            strict_all_chows: true,
            dead_wall_min_reserve: 0,
            wall_draw_direction: WallDrawDirection::Clockwise,
            dealing_mode: DealingMode::Fast,
            tie_breaker: TieBreaker::ClosestCounterClockwise,
            starting_bankroll: 1000,
            points_per_fan: 1,
            chicken_hand_base_points: 1,
            total_rounds: 4,
            skip_seating_and_dealer_roll: false,
            enable_guo_shui: true,
            enable_robbing_kong: true,
        }
    }
}

impl GameConfig {
    pub fn total_tiles(&self) -> usize {
        if self.include_flowers { 144 } else { 136 }
    }

    pub fn wall_stacks_per_side(&self) -> usize {
        self.total_tiles() / 8
    }
}
