use crate::hand::decompose_winning_hand;
use crate::scoring::score_winning_hand;
use crate::state::{ClaimOption, GameState, Meld, PlayerState, Seat};
use crate::tile::{Tile, TileKind, counts_from_tiles};

pub fn legal_concealed_kongs(player: &PlayerState) -> Vec<TileKind> {
    let counts = counts_from_tiles(&player.hand);
    counts
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| {
            if c == 4 {
                Some(TileKind::from_index(i))
            } else {
                None
            }
        })
        .collect()
}

pub fn legal_added_kongs(player: &PlayerState) -> Vec<TileKind> {
    let mut out = Vec::new();
    for m in &player.melds {
        if let Meld::Pung { kind, .. } = m
            && player.hand.iter().any(|t| t.kind == *kind)
        {
            out.push(*kind);
        }
    }
    out
}

pub fn can_declare_self_draw(state: &GameState, seat: Seat) -> bool {
    let p = state.player(seat);
    if p.hand.len() + p.melds.len() * 3 != 14 {
        return false;
    }
    let counts = counts_from_tiles(&p.hand);
    if decompose_winning_hand(&counts, p.melds.len()).is_empty() {
        return false;
    }
    if state.config.min_fan == 0 {
        return true;
    }
    score_winning_hand(
        &p.hand,
        &p.melds,
        &p.flowers,
        state.config.include_flowers,
        state.seat_wind(seat),
        state.round_wind,
        true,
        p.hand.last().copied(),
        state.config.scoring_mode,
        state.config.strict_all_chows,
        state.config.points_per_fan,
        state.config.chicken_hand_base_points,
        None,
        seat,
    )
    .map(|b| b.total_fan >= state.config.min_fan)
    .unwrap_or(false)
}

/// Whether `seat` may legally win by claiming `tile`, taken from `discarder`.
/// For robbing the Kong, `discarder` is the seat declaring the Added Kong.
pub fn can_claim_mahjong(state: &GameState, seat: Seat, tile: Tile, discarder: Seat) -> bool {
    let p = state.player(seat);
    let mut test_hand = p.hand.clone();
    test_hand.push(tile);
    let counts = counts_from_tiles(&test_hand);
    if decompose_winning_hand(&counts, p.melds.len()).is_empty() {
        return false;
    }
    if state.config.min_fan == 0 {
        return true;
    }
    score_winning_hand(
        &test_hand,
        &p.melds,
        &p.flowers,
        state.config.include_flowers,
        state.seat_wind(seat),
        state.round_wind,
        false,
        Some(tile),
        state.config.scoring_mode,
        state.config.strict_all_chows,
        state.config.points_per_fan,
        state.config.chicken_hand_base_points,
        Some(discarder),
        seat,
    )
    .map(|b| b.total_fan >= state.config.min_fan)
    .unwrap_or(false)
}

/// Claim window for robbing a Kong: only Mahjong is offered, to players not restricted by Guo Shui.
pub fn eligible_claims_for_kong_robbery(
    state: &GameState,
    kong_seat: Seat,
    tile: Tile,
) -> [Vec<ClaimOption>; 4] {
    let mut eligible: [Vec<ClaimOption>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for seat in Seat::ALL {
        if seat == kong_seat || state.guo_shui[seat.index()] {
            continue;
        }
        if can_claim_mahjong(state, seat, tile, kong_seat) {
            eligible[seat.index()].push(ClaimOption::Mahjong);
        }
    }
    eligible
}

pub fn eligible_claims_for_discard(
    state: &GameState,
    discarder: Seat,
    tile: Tile,
) -> [Vec<ClaimOption>; 4] {
    let mut eligible: [Vec<ClaimOption>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let next_seat = discarder.next();
    let kind = tile.kind;
    let Some(_) = kind.index() else {
        return eligible;
    };

    for seat in Seat::ALL {
        if seat == discarder {
            continue;
        }
        let p = state.player(seat);
        let mut opts = Vec::new();

        // Check Mahjong (Priority 3); Guo Shui blocks wins after a pass until the next draw
        if !state.guo_shui[seat.index()] && can_claim_mahjong(state, seat, tile, discarder) {
            opts.push(ClaimOption::Mahjong);
        }

        // Check Pung / Exposed Kong (Priority 2)
        let match_count = p.hand.iter().filter(|t| t.kind == kind).count();
        if match_count >= 3 && state.wall.remaining_total() > 0 {
            opts.push(ClaimOption::ExposedKong);
        }
        if match_count >= 2 {
            opts.push(ClaimOption::Pung);
        }

        // Check Chow (Priority 1 — only player immediately CCW / right of discarder)
        if seat == next_seat
            && let TileKind::Suit { suit, rank } = kind
        {
            for start in 1u8..=7 {
                if rank < start || rank > start + 2 {
                    continue;
                }
                let ok = (start..=start + 2).all(|r| {
                    r == rank
                        || p.hand
                            .iter()
                            .any(|t| t.kind == TileKind::Suit { suit, rank: r })
                });
                if ok {
                    opts.push(ClaimOption::Chow { start });
                }
            }
        }

        eligible[seat.index()] = opts;
    }

    eligible
}
