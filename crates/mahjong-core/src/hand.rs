use crate::tile::{HandCounts, NUM_TILE_KINDS, Suit, TileKind};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ConcealedMeld {
    Chow { suit: Suit, start: u8 },
    Pung { kind: TileKind },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum SpecialHandKind {
    SevenPairs,
    ThirteenOrphans,
    GreaterHonors,   // 七星不靠
    KnittedStraight, // 全不靠
    LesserHonors,    // 组合龙
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum HandDecomposition {
    Standard {
        pair: TileKind,
        concealed_melds: Vec<ConcealedMeld>,
    },
    Special(SpecialHandKind),
}

/// Finds all valid winning decompositions for `counts` given `exposed_melds_count`.
pub fn decompose_winning_hand(
    counts: &HandCounts,
    exposed_melds_count: usize,
) -> Vec<HandDecomposition> {
    let mut results = Vec::new();
    let total_tiles: u8 = counts.iter().sum();

    if exposed_melds_count == 0 && total_tiles == 14 {
        if is_seven_pairs(counts) {
            results.push(HandDecomposition::Special(SpecialHandKind::SevenPairs));
        }
        if is_thirteen_orphans(counts) {
            results.push(HandDecomposition::Special(SpecialHandKind::ThirteenOrphans));
        }
        if is_greater_honors(counts) {
            results.push(HandDecomposition::Special(SpecialHandKind::GreaterHonors));
        } else if is_knitted_straight(counts) {
            results.push(HandDecomposition::Special(SpecialHandKind::KnittedStraight));
        }
    }

    // Lesser Honors (组合龙): 3 knitted 1-4-7/2-5-8/3-6-9 across 3 suits + 1 meld + 1 pair
    if exposed_melds_count <= 1 {
        if let Some(decomp) = check_lesser_honors(counts, exposed_melds_count) {
            results.push(decomp);
        }
    }

    // Standard 4 melds + 1 pair
    if exposed_melds_count <= 4 {
        let needed_melds = 4 - exposed_melds_count;
        if total_tiles as usize == needed_melds * 3 + 2 {
            let mut working = *counts;
            for pair_idx in 0..NUM_TILE_KINDS {
                if working[pair_idx] >= 2 {
                    working[pair_idx] -= 2;
                    let mut melds = Vec::with_capacity(needed_melds);
                    solve_melds(
                        &mut working,
                        needed_melds,
                        0,
                        &mut melds,
                        pair_idx,
                        &mut results,
                    );
                    working[pair_idx] += 2;
                }
            }
        }
    }

    // Deduplicate identical decompositions (e.g. from search order)
    results.dedup();
    results
}

fn solve_melds(
    counts: &mut HandCounts,
    needed: usize,
    start_idx: usize,
    melds: &mut Vec<ConcealedMeld>,
    pair_idx: usize,
    out: &mut Vec<HandDecomposition>,
) {
    if needed == 0 {
        out.push(HandDecomposition::Standard {
            pair: TileKind::from_index(pair_idx),
            concealed_melds: melds.clone(),
        });
        return;
    }

    let mut i = start_idx;
    while i < NUM_TILE_KINDS && counts[i] == 0 {
        i += 1;
    }
    if i >= NUM_TILE_KINDS {
        return;
    }

    // Option 1: Pung at i
    if counts[i] >= 3 {
        counts[i] -= 3;
        melds.push(ConcealedMeld::Pung {
            kind: TileKind::from_index(i),
        });
        solve_melds(counts, needed - 1, i, melds, pair_idx, out);
        melds.pop();
        counts[i] += 3;
    }

    // Option 2: Chow starting at i (only valid for suited tiles rank 1..=7)
    if i < 27 {
        let rank_in_suit = i % 9;
        if rank_in_suit <= 6 && counts[i + 1] >= 1 && counts[i + 2] >= 1 {
            counts[i] -= 1;
            counts[i + 1] -= 1;
            counts[i + 2] -= 1;
            melds.push(ConcealedMeld::Chow {
                suit: Suit::from_index(i / 9),
                start: rank_in_suit as u8 + 1,
            });
            solve_melds(counts, needed - 1, i, melds, pair_idx, out);
            melds.pop();
            counts[i] += 1;
            counts[i + 1] += 1;
            counts[i + 2] += 1;
        }
    }
}

pub fn is_seven_pairs(counts: &HandCounts) -> bool {
    let mut pairs = 0u8;
    for &c in counts {
        if c == 2 {
            pairs += 1;
        } else if c == 4 {
            pairs += 2;
        } else if c != 0 {
            return false;
        }
    }
    pairs == 7
}

pub fn is_thirteen_orphans(counts: &HandCounts) -> bool {
    const ORPHANS: [usize; 13] = [
        0, 8, // Circles 1, 9
        9, 17, // Bams 1, 9
        18, 26, // Craks 1, 9
        27, 28, 29, 30, // E, S, W, N
        31, 32, 33, // Red, Green, White
    ];
    let mut has_pair = false;
    let total: u8 = counts.iter().sum();
    if total != 14 {
        return false;
    }
    for &idx in &ORPHANS {
        match counts[idx] {
            1 => {}
            2 => {
                if has_pair {
                    return false;
                }
                has_pair = true;
            }
            _ => return false,
        }
    }
    has_pair
}

/// Seven distinct knitted triples across 3 suits + all 7 distinct honors (七星不靠).
pub fn is_greater_honors(counts: &HandCounts) -> bool {
    // Must have 1 of each honor (indices 27..34)
    for idx in 27..34 {
        if counts[idx] != 1 {
            return false;
        }
    }
    // Remaining 7 tiles must be distinct singles forming subsets of 3 shifted knitted triples
    let perms = knitted_suit_permutations();
    for p in perms {
        let mut ok = true;
        let mut total_suited = 0u8;
        for (suit_idx, &base) in p.iter().enumerate() {
            for r in 0..9 {
                let c = counts[suit_idx * 9 + r];
                if c > 1 {
                    ok = false;
                    break;
                }
                if c == 1 {
                    if r % 3 != base {
                        ok = false;
                        break;
                    }
                    total_suited += 1;
                }
            }
            if !ok {
                break;
            }
        }
        if ok && total_suited == 7 {
            return true;
        }
    }
    false
}

/// All 14 tiles distinct singles chosen from knitted suit triples + honors (全不靠).
pub fn is_knitted_straight(counts: &HandCounts) -> bool {
    if counts.iter().any(|&c| c > 1) || counts.iter().sum::<u8>() != 14 {
        return false;
    }
    let perms = knitted_suit_permutations();
    for p in perms {
        let mut ok = true;
        for (suit_idx, &base) in p.iter().enumerate() {
            for r in 0..9 {
                if counts[suit_idx * 9 + r] == 1 && r % 3 != base {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        if ok {
            return true;
        }
    }
    false
}

/// Lesser Honors / Knitted Straight inside a standard hand (组合龙).
fn check_lesser_honors(
    counts: &HandCounts,
    exposed_melds_count: usize,
) -> Option<HandDecomposition> {
    let needed_extra_melds = 1usize.saturating_sub(exposed_melds_count);
    for p in knitted_suit_permutations() {
        let mut rem = *counts;
        let mut ok = true;
        for (suit_idx, &base) in p.iter().enumerate() {
            for k in 0..3 {
                let idx = suit_idx * 9 + base + k * 3;
                if rem[idx] == 0 {
                    ok = false;
                    break;
                }
                rem[idx] -= 1;
            }
            if !ok {
                break;
            }
        }
        if !ok {
            continue;
        }
        let rem_total: u8 = rem.iter().sum();
        if rem_total as usize != needed_extra_melds * 3 + 2 {
            continue;
        }
        let mut dummy = Vec::new();
        for pair_idx in 0..NUM_TILE_KINDS {
            if rem[pair_idx] >= 2 {
                rem[pair_idx] -= 2;
                let mut melds = Vec::new();
                solve_melds(
                    &mut rem,
                    needed_extra_melds,
                    0,
                    &mut melds,
                    pair_idx,
                    &mut dummy,
                );
                rem[pair_idx] += 2;
                if !dummy.is_empty() {
                    return Some(HandDecomposition::Special(SpecialHandKind::LesserHonors));
                }
            }
        }
    }
    None
}

fn knitted_suit_permutations() -> [[usize; 3]; 6] {
    [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ]
}

/// Returns all tile kinds (0..34) that complete a winning hand when added to a 13-tile hand.
pub fn winning_waits(counts: &HandCounts, exposed_melds_count: usize) -> Vec<TileKind> {
    let mut waits = Vec::new();
    let mut test = *counts;
    for idx in 0..NUM_TILE_KINDS {
        if test[idx] >= 4 {
            continue;
        }
        test[idx] += 1;
        if !decompose_winning_hand(&test, exposed_melds_count).is_empty() {
            waits.push(TileKind::from_index(idx));
        }
        test[idx] -= 1;
    }
    waits
}

/// Fast heuristic shanten estimator (lower is better; -1 = complete hand, 0 = tenpai).
pub fn estimate_shanten(counts: &HandCounts, exposed_melds_count: usize) -> i32 {
    let needed = 4i32 - exposed_melds_count as i32;
    let mut best = 8i32;

    // Try standard hand with greedy partial-set count (fast enough for AI & hints)
    let mut c = *counts;
    fn dfs(
        c: &mut HandCounts,
        i: usize,
        melds: i32,
        partials: i32,
        pairs: i32,
        needed: i32,
        best: &mut i32,
    ) {
        let mut idx = i;
        while idx < NUM_TILE_KINDS && c[idx] == 0 {
            idx += 1;
        }
        if idx >= NUM_TILE_KINDS {
            let eff_melds = melds.min(needed);
            let eff_partials = partials.min(needed - eff_melds);
            let has_pair = if pairs > 0 { 1 } else { 0 };
            let shanten = (needed - eff_melds) * 2 - eff_partials - has_pair;
            if shanten < *best {
                *best = shanten;
            }
            return;
        }
        // Complete pung
        if c[idx] >= 3 {
            c[idx] -= 3;
            dfs(c, idx, melds + 1, partials, pairs, needed, best);
            c[idx] += 3;
        }
        // Complete chow
        if idx < 27 && idx % 9 <= 6 && c[idx + 1] > 0 && c[idx + 2] > 0 {
            c[idx] -= 1;
            c[idx + 1] -= 1;
            c[idx + 2] -= 1;
            dfs(c, idx, melds + 1, partials, pairs, needed, best);
            c[idx] += 1;
            c[idx + 1] += 1;
            c[idx + 2] += 1;
        }
        // Pair (if we haven't used too many partials)
        if c[idx] >= 2 {
            c[idx] -= 2;
            dfs(
                c,
                idx,
                melds,
                partials + if pairs > 0 { 1 } else { 0 },
                pairs + 1,
                needed,
                best,
            );
            c[idx] += 2;
        }
        // Proto-chow adjacent
        if idx < 27 && idx % 9 <= 7 && c[idx + 1] > 0 && partials + melds < needed + 1 {
            c[idx] -= 1;
            c[idx + 1] -= 1;
            dfs(c, idx, melds, partials + 1, pairs, needed, best);
            c[idx] += 1;
            c[idx + 1] += 1;
        }
        // Proto-chow gapped
        if idx < 27 && idx % 9 <= 6 && c[idx + 2] > 0 && partials + melds < needed + 1 {
            c[idx] -= 1;
            c[idx + 2] -= 1;
            dfs(c, idx, melds, partials + 1, pairs, needed, best);
            c[idx] += 1;
            c[idx + 2] += 1;
        }
        // Skip one copy of idx (limit branching slightly for deep isolated hands)
        let saved = c[idx];
        c[idx] = 0;
        dfs(c, idx + 1, melds, partials, pairs, needed, best);
        c[idx] = saved;
    }

    // Prune branching on very messy hands using a quick upper-bound pass first
    if !decompose_winning_hand(counts, exposed_melds_count).is_empty() {
        return -1;
    }
    let mut best_std = 8i32;
    dfs(&mut c, 0, 0, 0, 0, needed, &mut best_std);
    best = best.min(best_std);

    // Seven Pairs shanten (only when 0 exposed melds)
    if exposed_melds_count == 0 {
        let mut pair_count = 0i32;
        let mut kinds = 0i32;
        for &n in counts {
            if n >= 2 {
                pair_count += (n / 2) as i32;
            }
            if n >= 1 {
                kinds += 1;
            }
        }
        let sp = 6 - pair_count + (7 - kinds).max(0);
        best = best.min(sp);
    }

    best.max(0)
}
