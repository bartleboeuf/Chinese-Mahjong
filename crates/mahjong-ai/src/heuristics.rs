use mahjong_core::{
    GameState, HandCounts, NUM_TILE_KINDS, Seat, Suit, Tile, TileKind, counts_from_tiles,
    estimate_shanten,
};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Difficulty {
    Easy,
    Standard,
}

/// Counts visible copies of each tile kind across all discard pools and exposed melds.
pub fn visible_tile_counts(state: &GameState, viewer: Seat) -> HandCounts {
    let mut vis = [0u8; NUM_TILE_KINDS];
    for s in Seat::ALL {
        let p = state.player(s);
        for t in &p.discards {
            if let Some(i) = t.kind.index() {
                vis[i] += 1;
            }
        }
        for m in &p.melds {
            for t in m.tiles() {
                if let Some(i) = t.kind.index() {
                    if !m.is_concealed() || s == viewer {
                        vis[i] += 1;
                    }
                }
            }
        }
    }
    for t in &state.player(viewer).hand {
        if let Some(i) = t.kind.index() {
            vis[i] += 1;
        }
    }
    vis
}

/// Evaluates how valuable keeping a tile is (lower score = better candidate to discard).
pub fn discard_value(state: &GameState, seat: Seat, tile: Tile, difficulty: Difficulty) -> i32 {
    let p = state.player(seat);
    let mut remaining_hand = p.hand.clone();
    if let Some(pos) = remaining_hand.iter().position(|t| t.id == tile.id) {
        remaining_hand.remove(pos);
    }
    let counts = counts_from_tiles(&remaining_hand);

    let shanten = estimate_shanten(&counts, p.melds.len());
    // Lower shanten after discarding means this tile is less useful (we want to maximize score -> negate shanten)
    let mut score = shanten * 100;

    if difficulty == Difficulty::Easy {
        // Light heuristic only
        if let Some(idx) = tile.kind.index() {
            score += (counts[idx] as i32) * 15;
        }
        return score;
    }

    // Connectivity / shape value for Standard AI
    let mut suit_counts = [0i32; 3];
    for t in &remaining_hand {
        if let Some(s) = t.kind.suit() {
            suit_counts[s.index()] += 1;
        }
    }

    match tile.kind {
        TileKind::Suit { suit, rank } => {
            let base = suit.index() * 9;
            let idx = base + (rank as usize - 1);
            let same = counts[idx] as i32;
            score += same * 28;
            // Adjacent / gapped neighbors
            if rank > 1 && counts[idx - 1] > 0 {
                score += 18;
            }
            if rank < 9 && counts[idx + 1] > 0 {
                score += 18;
            }
            if rank > 2 && counts[idx - 2] > 0 {
                score += 9;
            }
            if rank < 8 && counts[idx + 2] > 0 {
                score += 9;
            }
            // Middle tiles (3..=7) are more flexible than terminals (1,9)
            score += match rank {
                1 | 9 => 0,
                2 | 8 => 4,
                _ => 8,
            };
            // Gentle flush bias if one suit dominates
            let s_cnt = suit_counts[suit.index()];
            if s_cnt >= 6 {
                score += 10;
            } else if s_cnt == 0 {
                score -= 8;
            }
        }
        TileKind::Wind(w) => {
            let idx = 27 + w.index();
            let same = counts[idx] as i32;
            let bonus = if w == state.seat_wind(seat) || w == state.round_wind {
                14
            } else {
                0
            };
            score += same * 32 + bonus - 6;
        }
        TileKind::Dragon(d) => {
            let idx = 31 + d.index();
            let same = counts[idx] as i32;
            score += same * 36 + 10;
        }
        TileKind::Flower(_) | TileKind::Season(_) => score -= 1000,
    }

    // Defensive safety: slightly prefer discarding tiles that already appear in discards
    let vis = visible_tile_counts(state, seat);
    if let Some(idx) = tile.kind.index() {
        let already_out = vis[idx].saturating_sub(counts[idx] + 1) as i32;
        score -= already_out * 4;
    }

    // Check if we can also keep a dominant suit
    let _ = Suit::ALL;
    score
}
