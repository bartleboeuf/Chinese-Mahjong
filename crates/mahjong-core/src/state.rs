use crate::config::GameConfig;
use crate::tile::{Suit, Tile, TileKind, Wind};

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct Seat(pub u8);

impl Seat {
    pub const ALL: [Seat; 4] = [Seat(0), Seat(1), Seat(2), Seat(3)];

    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn next(self) -> Seat {
        Seat((self.0 + 1) % 4)
    }

    pub const fn prev(self) -> Seat {
        Seat((self.0 + 3) % 4)
    }

    pub const fn distance_ccw(self, to: Seat) -> u8 {
        (to.0 + 4 - self.0) % 4
    }
}

/// Deterministic zero-dependency PRNG (xorshift64*).
#[derive(Clone, Debug)]
pub struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn range_u8(&mut self, max_exclusive: u8) -> u8 {
        (self.next_u64() % max_exclusive as u64) as u8
    }

    pub fn roll_die(&mut self) -> u8 {
        self.range_u8(6) + 1
    }

    pub fn roll_pair(&mut self) -> (u8, u8) {
        (self.roll_die(), self.roll_die())
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let n = slice.len();
        if n <= 1 {
            return;
        }
        for i in (1..n).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Meld {
    Chow {
        suit: Suit,
        start: u8,
        tiles: [Tile; 3],
        claimed_from: Seat,
        claimed_tile: Tile,
    },
    Pung {
        kind: TileKind,
        tiles: [Tile; 3],
        claimed_from: Seat,
        claimed_tile: Tile,
    },
    ExposedKong {
        kind: TileKind,
        tiles: [Tile; 4],
        claimed_from: Seat,
        claimed_tile: Tile,
    },
    AddedKong {
        kind: TileKind,
        tiles: [Tile; 4],
        original_from: Seat,
    },
    ConcealedKong {
        kind: TileKind,
        tiles: [Tile; 4],
    },
}

impl Meld {
    pub fn tiles(&self) -> &[Tile] {
        match self {
            Meld::Chow { tiles, .. } | Meld::Pung { tiles, .. } => tiles,
            Meld::ExposedKong { tiles, .. }
            | Meld::AddedKong { tiles, .. }
            | Meld::ConcealedKong { tiles, .. } => tiles,
        }
    }

    pub fn is_kong(&self) -> bool {
        matches!(
            self,
            Meld::ExposedKong { .. } | Meld::AddedKong { .. } | Meld::ConcealedKong { .. }
        )
    }

    pub fn is_melded_kong(&self) -> bool {
        matches!(self, Meld::ExposedKong { .. } | Meld::AddedKong { .. })
    }

    pub fn is_concealed_kong(&self) -> bool {
        matches!(self, Meld::ConcealedKong { .. })
    }

    pub fn is_pung_or_kong(&self) -> bool {
        !matches!(self, Meld::Chow { .. })
    }

    pub fn is_chow(&self) -> bool {
        matches!(self, Meld::Chow { .. })
    }

    pub fn tile_kind(&self) -> TileKind {
        match self {
            Meld::Chow { suit, start, .. } => TileKind::Suit {
                suit: *suit,
                rank: *start,
            },
            Meld::Pung { kind, .. }
            | Meld::ExposedKong { kind, .. }
            | Meld::AddedKong { kind, .. }
            | Meld::ConcealedKong { kind, .. } => *kind,
        }
    }

    pub fn is_concealed(&self) -> bool {
        matches!(self, Meld::ConcealedKong { .. })
    }
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub seat: Seat,
    pub wind: Wind,
    pub bankroll: i32,
    pub hand: Vec<Tile>,
    pub melds: Vec<Meld>,
    pub flowers: Vec<Tile>,
    pub discards: Vec<Tile>,
}

impl PlayerState {
    pub fn new(seat: Seat, wind: Wind, bankroll: i32) -> Self {
        Self {
            seat,
            wind,
            bankroll,
            hand: Vec::with_capacity(14),
            melds: Vec::with_capacity(4),
            flowers: Vec::new(),
            discards: Vec::new(),
        }
    }

    pub fn sort_hand(&mut self) {
        self.hand.sort_by_key(|t| (t.kind.sort_key(), t.id));
    }

    pub fn reset_for_new_hand(&mut self, wind: Wind) {
        self.wind = wind;
        self.hand.clear();
        self.melds.clear();
        self.flowers.clear();
        self.discards.clear();
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ClaimOption {
    Mahjong,
    ExposedKong,
    Pung,
    Chow { start: u8 },
}

impl ClaimOption {
    pub const fn priority(self) -> u8 {
        match self {
            ClaimOption::Mahjong => 3,
            ClaimOption::ExposedKong | ClaimOption::Pung => 2,
            ClaimOption::Chow { .. } => 1,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ClaimDecision {
    Pass,
    Claim(ClaimOption),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum TurnAction {
    Discard { tile_id: u8 },
    ConcealedKong { kind: TileKind },
    AddedKong { kind: TileKind },
    DeclareSelfDrawMahjong,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum PlayerCommand {
    StartHand,
    RollDealer { seat: Seat },
    RollWallBreak { seat: Seat },
    Turn { seat: Seat, action: TurnAction },
    RespondClaim { seat: Seat, decision: ClaimDecision },
    NextHand,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FanItem {
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub fans: u32,
    pub count: u32,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ScoreBreakdown {
    pub items: Vec<FanItem>,
    pub hand_fan: u32,
    pub flower_fan: u32,
    pub total_fan: u32,
    pub payout_per_payer: i32,
    pub payers: Vec<Seat>,
    pub is_self_draw: bool,
    pub is_all_flowers: bool,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WinInfo {
    pub winner: Seat,
    pub winning_tile: Option<Tile>,
    pub from: Option<Seat>, // None = self-draw or all-flowers
    pub hand_snapshot: Vec<Tile>,
    pub melds_snapshot: Vec<Meld>,
    pub flowers_snapshot: Vec<Tile>,
    pub score: ScoreBreakdown,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum HandOutcome {
    Win {
        wins: Vec<WinInfo>,
        deltas: [i32; 4],
    },
    WallDraw,
}

#[derive(Clone, Debug)]
pub enum GamePhase {
    DealerSelection {
        rolls: [Option<(u8, u8)>; 4],
    },
    WallBreak {
        dealer_roll: Option<(u8, u8)>,
        breaker_seat: Option<Seat>,
        breaker_roll: Option<(u8, u8)>,
    },
    AwaitingTurn {
        seat: Seat,
        drawn_tile: Option<Tile>,
        can_self_kong: Vec<TileKind>,
        can_added_kong: Vec<TileKind>,
        can_tsumo: bool,
    },
    AwaitingClaims {
        /// Seat that discarded `tile`, or the seat declaring an Added Kong when `robbing_kong` is set.
        discarder: Seat,
        tile: Tile,
        eligible: [Vec<ClaimOption>; 4],
        responses: [Option<ClaimDecision>; 4],
        robbing_kong: bool,
    },
    HandOver {
        outcome: HandOutcome,
    },
    MatchOver {
        final_scores: [i32; 4],
        winner: Seat,
    },
}

#[derive(Clone, Debug)]
pub enum GameEvent {
    DiceRolled {
        seat: Seat,
        dice: (u8, u8),
    },
    DealerChosen {
        seat: Seat,
    },
    WallBroken {
        side: Seat,
        offset: usize,
    },
    HandDealt,
    FlowerReplaced {
        seat: Seat,
        flower: Tile,
        replacement: Option<Tile>,
    },
    TileDrawn {
        seat: Seat,
        tile: Tile,
    },
    TileDiscarded {
        seat: Seat,
        tile: Tile,
    },
    MeldClaimed {
        seat: Seat,
        meld: Meld,
    },
    ClaimWindowOpened {
        discarder: Seat,
        tile: Tile,
    },
    HandWon {
        outcome: HandOutcome,
    },
    WallExhausted,
    DealerRotated {
        new_dealer: Seat,
        round_wind: Wind,
        round_index: u8,
    },
    MatchFinished {
        winner: Seat,
    },
}

#[derive(Clone, Debug)]
pub struct WallState {
    pub tiles: Vec<Tile>,
    pub live_cursor: usize,
    pub dead_end: usize, // exclusive upper bound for remaining tiles
    pub break_side: Option<Seat>,
    pub break_offset: usize,
    pub stack_len_per_side: usize,
}

impl WallState {
    pub fn new(tiles: Vec<Tile>, stack_len_per_side: usize) -> Self {
        let len = tiles.len();
        Self {
            tiles,
            live_cursor: 0,
            dead_end: len,
            break_side: None,
            break_offset: 0,
            stack_len_per_side,
        }
    }

    pub fn remaining_total(&self) -> usize {
        self.dead_end.saturating_sub(self.live_cursor)
    }

    pub fn remaining_live(&self, reserve: usize) -> usize {
        self.remaining_total().saturating_sub(reserve)
    }

    pub fn draw_live(&mut self, reserve: usize) -> Option<Tile> {
        if self.remaining_live(reserve) == 0 {
            return None;
        }
        let tile = self.tiles[self.live_cursor];
        self.live_cursor += 1;
        Some(tile)
    }

    pub fn draw_dead(&mut self) -> Option<Tile> {
        if self.remaining_total() == 0 {
            return None;
        }
        self.dead_end -= 1;
        Some(self.tiles[self.dead_end])
    }
}

#[derive(Clone, Debug)]
pub struct GameState {
    pub config: GameConfig,
    pub rng: SimpleRng,
    pub players: [PlayerState; 4],
    pub dealer: Seat,
    pub round_wind: Wind,
    pub round_index: u8,    // 0..total_rounds
    pub hands_in_round: u8, // counts dealer rotations within current round (0..4)
    pub hand_number: u32,   // 1-indexed total hands played
    pub wall: WallState,
    pub phase: GamePhase,
    pub last_discard: Option<(Seat, Tile)>,
    pub last_dice: Option<(Seat, (u8, u8))>,
    /// Per seat: passed a winning claim, so cannot win on discards until that seat's next draw.
    pub guo_shui: [bool; 4],
    pub history_events: Vec<GameEvent>,
}

impl GameState {
    pub fn seat_wind(&self, seat: Seat) -> Wind {
        Wind::from_index(self.dealer.distance_ccw(seat) as usize)
    }

    pub fn player(&self, seat: Seat) -> &PlayerState {
        &self.players[seat.index()]
    }

    pub fn player_mut(&mut self, seat: Seat) -> &mut PlayerState {
        &mut self.players[seat.index()]
    }

    /// Total tiles currently accounted for anywhere on the table (invariant check).
    pub fn total_tile_count(&self) -> usize {
        let wall_rem = self.wall.remaining_total();
        let players_sum: usize = self
            .players
            .iter()
            .map(|p| {
                p.hand.len()
                    + p.melds.iter().map(|m| m.tiles().len()).sum::<usize>()
                    + p.flowers.len()
                    + p.discards.len()
            })
            .sum();
        wall_rem + players_sum
    }

    /// Total bankroll across all 4 seats (conservation invariant).
    pub fn total_bankroll(&self) -> i32 {
        self.players.iter().map(|p| p.bankroll).sum()
    }
}
