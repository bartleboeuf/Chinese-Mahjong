use crate::heuristics::{Difficulty, discard_value};
use mahjong_core::{
    ClaimDecision, ClaimOption, GamePhase, GameState, Seat, TurnAction, counts_from_tiles,
    estimate_shanten,
};

pub trait BotPolicy {
    fn choose_turn_action(&self, state: &GameState, seat: Seat) -> TurnAction;
    fn choose_claim(
        &self,
        state: &GameState,
        seat: Seat,
        tile: mahjong_core::Tile,
        options: &[ClaimOption],
    ) -> ClaimDecision;
}

#[derive(Copy, Clone, Debug)]
pub struct HeuristicBot {
    pub difficulty: Difficulty,
}

impl HeuristicBot {
    pub fn new(difficulty: Difficulty) -> Self {
        Self { difficulty }
    }
}

impl BotPolicy for HeuristicBot {
    fn choose_turn_action(&self, state: &GameState, seat: Seat) -> TurnAction {
        let (can_tsumo, can_self_kong, can_added_kong) = match &state.phase {
            GamePhase::AwaitingTurn {
                can_tsumo,
                can_self_kong,
                can_added_kong,
                ..
            } => (
                *can_tsumo,
                can_self_kong.as_slice(),
                can_added_kong.as_slice(),
            ),
            _ => (false, &[][..], &[][..]),
        };

        if can_tsumo {
            return TurnAction::DeclareSelfDrawMahjong;
        }

        // Declare concealed/added kong if wall has tiles left
        if state.wall.remaining_total() > 2 {
            if let Some(&kind) = can_self_kong.first() {
                return TurnAction::ConcealedKong { kind };
            }
            if self.difficulty == Difficulty::Standard {
                if let Some(&kind) = can_added_kong.first() {
                    return TurnAction::AddedKong { kind };
                }
            }
        }

        let p = state.player(seat);
        let best_discard = p
            .hand
            .iter()
            .copied()
            .min_by_key(|&tile| (discard_value(state, seat, tile, self.difficulty), tile.id))
            .expect("player hand must be non-empty on turn");

        TurnAction::Discard {
            tile_id: best_discard.id,
        }
    }

    fn choose_claim(
        &self,
        state: &GameState,
        seat: Seat,
        tile: mahjong_core::Tile,
        options: &[ClaimOption],
    ) -> ClaimDecision {
        if options.is_empty() {
            return ClaimDecision::Pass;
        }
        // Always declare Mahjong when eligible
        if options.contains(&ClaimOption::Mahjong) {
            return ClaimDecision::Claim(ClaimOption::Mahjong);
        }

        let p = state.player(seat);
        let current_counts = counts_from_tiles(&p.hand);
        let current_shanten = estimate_shanten(&current_counts, p.melds.len());

        // Consider Exposed Kong if it's available and wall isn't nearly empty
        if options.contains(&ClaimOption::ExposedKong) && state.wall.remaining_total() > 2 {
            return ClaimDecision::Claim(ClaimOption::ExposedKong);
        }

        // Consider Pung
        if options.contains(&ClaimOption::Pung) {
            let mut next_hand = p.hand.clone();
            let mut removed = 0;
            next_hand.retain(|t| {
                if t.kind == tile.kind && removed < 2 {
                    removed += 1;
                    false
                } else {
                    true
                }
            });
            let next_shanten = estimate_shanten(&counts_from_tiles(&next_hand), p.melds.len() + 1);
            if next_shanten <= current_shanten || self.difficulty == Difficulty::Easy {
                return ClaimDecision::Claim(ClaimOption::Pung);
            }
        }

        // Consider best Chow
        if self.difficulty == Difficulty::Standard {
            let mut best_chow: Option<(i32, u8)> = None;
            for &opt in options {
                if let ClaimOption::Chow { start } = opt {
                    if let mahjong_core::TileKind::Suit { suit, rank } = tile.kind {
                        let mut next_hand = p.hand.clone();
                        for r in start..=start + 2 {
                            if r == rank {
                                continue;
                            }
                            if let Some(pos) = next_hand.iter().position(|t| {
                                t.kind == mahjong_core::TileKind::Suit { suit, rank: r }
                            }) {
                                next_hand.remove(pos);
                            }
                        }
                        let next_shanten =
                            estimate_shanten(&counts_from_tiles(&next_hand), p.melds.len() + 1);
                        if next_shanten < current_shanten {
                            match best_chow {
                                None => best_chow = Some((next_shanten, start)),
                                Some((s, _)) if next_shanten < s => {
                                    best_chow = Some((next_shanten, start))
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            if let Some((_, start)) = best_chow {
                return ClaimDecision::Claim(ClaimOption::Chow { start });
            }
        }

        ClaimDecision::Pass
    }
}
