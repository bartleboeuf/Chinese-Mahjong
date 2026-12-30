use crate::config::ScoringMode;
use crate::hand::{ConcealedMeld, HandDecomposition, SpecialHandKind, decompose_winning_hand};
use crate::state::{FanItem, GameState, HandOutcome, Meld, ScoreBreakdown, Seat, WinInfo};
use crate::tile::{
    Dragon, HandCounts, NUM_TILE_KINDS, Suit, Tile, TileKind, Wind, counts_from_tiles,
};

/// Represents a unified meld (concealed or exposed) for pattern detection.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct EvalMeld {
    is_chow: bool,
    is_kong: bool,
    is_concealed: bool,
    is_melded_kong: bool,
    suit: Option<Suit>,
    rank: u8, // start rank for chow, rank for suited pung/kong, 0 for honor
    kind: TileKind,
}

#[derive(Clone, Debug)]
struct EvalHand {
    all_counts: HandCounts,
    melds: Vec<EvalMeld>,
    pair: Option<TileKind>,
    special: Option<SpecialHandKind>,
    concealed_hand: bool,
}

pub fn settle_all_flowers_win(state: &mut GameState, winner: Seat) -> HandOutcome {
    let base_fan = 88u32;
    let flower_fan = state.player(winner).flowers.len() as u32;
    let total_fan = base_fan + flower_fan;
    let payout_per_payer = total_fan as i32 * state.config.points_per_fan;
    let mut payers = Vec::new();
    let mut deltas = [0i32; 4];
    for s in Seat::ALL {
        if s != winner {
            payers.push(s);
            deltas[s.index()] -= payout_per_payer;
            deltas[winner.index()] += payout_per_payer;
            state.player_mut(s).bankroll -= payout_per_payer;
            state.player_mut(winner).bankroll += payout_per_payer;
        }
    }
    let score = ScoreBreakdown {
        items: vec![FanItem {
            name_en: "All Eight Flowers & Seasons",
            name_zh: "八仙过海",
            fans: base_fan,
            count: 1,
        }],
        hand_fan: base_fan,
        flower_fan,
        total_fan,
        payout_per_payer,
        payers,
        is_self_draw: true,
        is_all_flowers: true,
    };
    let win = WinInfo {
        winner,
        winning_tile: None,
        from: None,
        hand_snapshot: state.player(winner).hand.clone(),
        melds_snapshot: state.player(winner).melds.clone(),
        flowers_snapshot: state.player(winner).flowers.clone(),
        score,
    };
    HandOutcome::Win {
        wins: vec![win],
        deltas,
    }
}

/// Evaluates the highest-scoring valid Mahjong interpretation for a 14-tile (with melds) hand.
#[allow(clippy::too_many_arguments)] // public signature used by engine, rules, and tests
pub fn score_winning_hand(
    hand: &[Tile],
    melds: &[Meld],
    flowers: &[Tile],
    include_flowers: bool,
    seat_wind: Wind,
    prevalent_wind: Wind,
    is_self_draw: bool,
    winning_tile: Option<Tile>,
    scoring_mode: ScoringMode,
    strict_all_chows: bool,
    points_per_fan: i32,
    chicken_hand_base_points: i32,
    discarder: Option<Seat>,
    winner: Seat,
) -> Option<ScoreBreakdown> {
    let counts = counts_from_tiles(hand);
    let decomps = decompose_winning_hand(&counts, melds.len());
    if decomps.is_empty() {
        return None;
    }

    let mut all_counts = counts;
    for m in melds {
        for t in m.tiles() {
            if let Some(i) = t.kind.index() {
                all_counts[i] += 1;
            }
        }
    }
    let concealed_hand = melds.iter().all(|m| m.is_concealed());

    let mut best_items: Vec<FanItem> = Vec::new();
    let mut best_hand_fan: u32 = 0;
    let mut found_any = false;

    for decomp in decomps {
        let eval = match decomp {
            HandDecomposition::Standard {
                pair,
                concealed_melds,
            } => {
                let mut em = Vec::with_capacity(4);
                for m in melds {
                    em.push(eval_meld_from_exposed(m));
                }
                for cm in concealed_melds {
                    match cm {
                        ConcealedMeld::Chow { suit, start } => em.push(EvalMeld {
                            is_chow: true,
                            is_kong: false,
                            is_concealed: true,
                            is_melded_kong: false,
                            suit: Some(suit),
                            rank: start,
                            kind: TileKind::Suit { suit, rank: start },
                        }),
                        ConcealedMeld::Pung { kind } => em.push(EvalMeld {
                            is_chow: false,
                            is_kong: false,
                            is_concealed: true,
                            is_melded_kong: false,
                            suit: kind.suit(),
                            rank: kind.rank().unwrap_or(0),
                            kind,
                        }),
                    }
                }
                EvalHand {
                    all_counts,
                    melds: em,
                    pair: Some(pair),
                    special: None,
                    concealed_hand,
                }
            }
            HandDecomposition::Special(sp) => EvalHand {
                all_counts,
                melds: melds.iter().map(eval_meld_from_exposed).collect(),
                pair: None,
                special: Some(sp),
                concealed_hand,
            },
        };

        let items = evaluate_patterns(
            &eval,
            seat_wind,
            prevalent_wind,
            winning_tile,
            scoring_mode,
            strict_all_chows,
        );
        let fan_sum: u32 = items.iter().map(|it| it.fans * it.count).sum();
        if !found_any || fan_sum > best_hand_fan {
            found_any = true;
            best_hand_fan = fan_sum;
            best_items = items;
        }
    }

    if best_items.is_empty() {
        best_items.push(FanItem {
            name_en: "Chicken Hand",
            name_zh: "鸡和",
            fans: 0,
            count: 1,
        });
    }

    let flower_fan = if include_flowers {
        if flowers.is_empty() {
            1 // Document rule: +1 compensation if winner has zero flower/season tiles
        } else {
            flowers.len() as u32
        }
    } else {
        0
    };

    let total_fan = best_hand_fan + flower_fan;
    let payout_per_payer = if total_fan == 0 {
        chicken_hand_base_points
    } else {
        total_fan as i32 * points_per_fan
    };
    let payers = if is_self_draw {
        Seat::ALL.into_iter().filter(|&s| s != winner).collect()
    } else if let Some(d) = discarder {
        vec![d]
    } else {
        Seat::ALL.into_iter().filter(|&s| s != winner).collect()
    };

    Some(ScoreBreakdown {
        items: best_items,
        hand_fan: best_hand_fan,
        flower_fan,
        total_fan,
        payout_per_payer,
        payers,
        is_self_draw,
        is_all_flowers: false,
    })
}

fn eval_meld_from_exposed(m: &Meld) -> EvalMeld {
    let kind = m.tile_kind();
    EvalMeld {
        is_chow: m.is_chow(),
        is_kong: m.is_kong(),
        is_concealed: m.is_concealed(),
        is_melded_kong: m.is_melded_kong(),
        suit: kind.suit(),
        rank: kind.rank().unwrap_or(0),
        kind,
    }
}

fn push(
    items: &mut Vec<FanItem>,
    name_en: &'static str,
    name_zh: &'static str,
    fans: u32,
    count: u32,
) {
    if count > 0 {
        items.push(FanItem {
            name_en,
            name_zh,
            fans,
            count,
        });
    }
}

fn has_item(items: &[FanItem], name_en: &str) -> bool {
    items.iter().any(|it| it.name_en == name_en)
}

fn evaluate_patterns(
    h: &EvalHand,
    seat_wind: Wind,
    prevalent_wind: Wind,
    winning_tile: Option<Tile>,
    mode: ScoringMode,
    strict_all_chows: bool,
) -> Vec<FanItem> {
    let mut items = Vec::new();
    let excl = mode == ScoringMode::AdditiveWithExclusions;

    let c = &h.all_counts;
    let present_suits = [0, 1, 2]
        .iter()
        .filter(|&&s| (0..9).any(|r| c[s * 9 + r] > 0))
        .count();
    let has_winds = (27..31).any(|i| c[i] > 0);
    let has_dragons = (31..34).any(|i| c[i] > 0);
    let has_honors = has_winds || has_dragons;
    let has_terminals = [0, 8, 9, 17, 18, 26].iter().any(|&i| c[i] > 0);
    let all_kinds: Vec<TileKind> = (0..NUM_TILE_KINDS)
        .filter(|&i| c[i] > 0)
        .map(TileKind::from_index)
        .collect();

    let wind_pungs = h
        .melds
        .iter()
        .filter(|m| !m.is_chow && matches!(m.kind, TileKind::Wind(_)))
        .count();
    let dragon_pungs = h
        .melds
        .iter()
        .filter(|m| !m.is_chow && matches!(m.kind, TileKind::Dragon(_)))
        .count();
    let kongs = h.melds.iter().filter(|m| m.is_kong).count();
    let melded_kongs = h.melds.iter().filter(|m| m.is_melded_kong).count();
    let concealed_kongs = h
        .melds
        .iter()
        .filter(|m| m.is_kong && m.is_concealed)
        .count();
    let concealed_pungs = h
        .melds
        .iter()
        .filter(|m| !m.is_chow && m.is_concealed)
        .count();
    let chows: Vec<&EvalMeld> = h.melds.iter().filter(|m| m.is_chow).collect();
    let pungs: Vec<&EvalMeld> = h.melds.iter().filter(|m| !m.is_chow).collect();

    // --- 88 Fans ---
    if wind_pungs == 4 {
        push(&mut items, "Big Four Winds", "大四喜", 88, 1);
    }
    if dragon_pungs == 3 {
        push(&mut items, "Big 3 Dragons", "大三元", 88, 1);
    }
    if !all_kinds.is_empty() && all_kinds.iter().all(|k| k.is_green()) {
        push(&mut items, "All Green", "绿一色", 88, 1);
    }
    if h.concealed_hand && present_suits == 1 && !has_honors && is_nine_gates(c, winning_tile) {
        push(&mut items, "Nine Gates", "九莲宝灯", 88, 1);
    }
    if matches!(h.special, Some(SpecialHandKind::ThirteenOrphans)) {
        push(&mut items, "Thirteen Orphans", "十三幺", 88, 1);
    }

    // --- 64 Fans ---
    let all_terminals =
        !has_honors && !all_kinds.is_empty() && all_kinds.iter().all(|k| k.is_terminal());
    if all_terminals {
        push(&mut items, "All Terminals", "清幺九", 64, 1);
    }
    if wind_pungs == 3 && matches!(h.pair, Some(TileKind::Wind(_))) {
        push(&mut items, "Little Four Winds", "小四喜", 64, 1);
    }
    if dragon_pungs == 2 && matches!(h.pair, Some(TileKind::Dragon(_))) {
        push(&mut items, "Little 3 Dragons", "小三元", 64, 1);
    }
    if present_suits == 0 && has_honors {
        push(&mut items, "All Honors", "字一色", 64, 1);
    }

    // --- 48 Fans ---
    if chows.len() == 4
        && chows
            .iter()
            .all(|m| m.suit == chows[0].suit && m.rank == chows[0].rank)
    {
        push(&mut items, "Quad Chow", "一色四同顺", 48, 1);
    }
    if pungs.len() == 4
        && pungs
            .iter()
            .all(|m| m.suit.is_some() && m.suit == pungs[0].suit)
        && has_consecutive_ranks(&pungs, 4)
    {
        push(&mut items, "Four Pungs", "一色四节高", 48, 1);
    }

    // --- 32 Fans ---
    if chows.len() == 4
        && chows.iter().all(|m| m.suit == chows[0].suit)
        && has_shifted_chows(&chows, 4)
    {
        push(&mut items, "Four Chows", "一色四步高", 32, 1);
    }
    if kongs >= 3 {
        push(&mut items, "3 Kongs", "三杠", 32, 1);
    }
    let all_term_and_honor =
        has_honors && has_terminals && all_kinds.iter().all(|k| k.is_terminal_or_honor());
    if all_term_and_honor && !(excl && has_item(&items, "Thirteen Orphans")) {
        push(&mut items, "All Terminals and Honors", "混幺九", 32, 1);
    }

    // --- 24 Fans ---
    if matches!(h.special, Some(SpecialHandKind::SevenPairs)) {
        push(&mut items, "Seven Pairs", "七对", 24, 1);
    }
    if matches!(h.special, Some(SpecialHandKind::GreaterHonors)) {
        push(&mut items, "Greater Honors", "七星不靠", 24, 1);
    }
    if present_suits == 1
        && !has_honors
        && !(excl && (has_item(&items, "Nine Gates") || has_item(&items, "All Green")))
    {
        push(&mut items, "Full Flush", "清一色", 24, 1);
    }
    if !has_honors && all_kinds.iter().all(|k| matches!(k.rank(), Some(7..=9))) {
        push(&mut items, "Upper Tiles", "全大", 24, 1);
    }

    // --- 16 Fans ---
    if has_pure_straight(&chows) {
        push(&mut items, "Pure Straight", "清龙", 16, 1);
    }
    if has_three_suited_terminal_chows(&chows, h.pair) {
        push(&mut items, "3 Suited Chows", "三色双龙会", 16, 1);
    }
    if !(excl && has_item(&items, "Four Chows")) && has_pure_shifted_chows(&chows, 3) {
        push(&mut items, "Pure Chows", "一色三步高", 16, 1);
    }
    if h.special.is_none()
        && h.pair.and_then(|k| k.rank()) == Some(5)
        && h.melds.iter().all(|m| meld_contains_rank(m, 5))
    {
        push(&mut items, "All Fives", "全带五", 16, 1);
    }
    if has_triple_same_rank_pung(&pungs) {
        push(&mut items, "Triple Pung", "三同刻", 16, 1);
    }

    // --- 12 Fans ---
    if matches!(h.special, Some(SpecialHandKind::KnittedStraight)) {
        push(&mut items, "Knitted Straight", "全不靠", 12, 1);
    }
    if matches!(h.special, Some(SpecialHandKind::LesserHonors)) {
        push(&mut items, "Lesser Honors", "组合龙", 12, 1);
    }
    if !has_honors
        && all_kinds.iter().all(|k| matches!(k.rank(), Some(6..=9)))
        && !(excl && has_item(&items, "Upper Tiles"))
    {
        push(&mut items, "Upper Four", "大于五", 12, 1);
    }
    if !has_honors && all_kinds.iter().all(|k| matches!(k.rank(), Some(1..=4))) {
        push(&mut items, "Lower Four", "小于五", 12, 1);
    }
    if wind_pungs == 3
        && !(excl && (has_item(&items, "Big Four Winds") || has_item(&items, "Little Four Winds")))
    {
        push(&mut items, "Three Big Winds", "三风刻", 12, 1);
    }

    // --- 8 Fans ---
    if has_mixed_straight(&chows) {
        push(&mut items, "Mixed Straight", "花龙", 8, 1);
    }
    if !all_kinds.is_empty() && all_kinds.iter().all(|k| k.is_reversible()) {
        push(&mut items, "Reversible Tiles", "推不倒", 8, 1);
    }
    if has_mixed_triple_same_chow(&chows) {
        push(&mut items, "Mixed 3 Chow", "三色三同顺", 8, 1);
    }
    if has_mixed_consecutive_pungs(&pungs) {
        push(&mut items, "Mixed Pungs", "三色三节高", 8, 1);
    }

    // --- 6 Fans ---
    if pungs.len() == 4
        && !(excl
            && (has_item(&items, "Big Four Winds")
                || has_item(&items, "All Terminals")
                || has_item(&items, "All Honors")
                || has_item(&items, "All Terminals and Honors")
                || has_item(&items, "Four Pungs")))
    {
        push(&mut items, "All Pungs", "碰碰和", 6, 1);
    }
    if present_suits == 1 && has_honors && !(excl && (has_item(&items, "All Terminals and Honors")))
    {
        push(&mut items, "One Type", "混一色", 6, 1);
    }
    if has_mixed_shifted_chows(&chows) {
        push(&mut items, "Mixed Chows", "三色三步高", 6, 1);
    }
    let has_dots = (0..9).any(|i| c[i] > 0);
    let has_bams = (9..18).any(|i| c[i] > 0);
    let has_craks = (18..27).any(|i| c[i] > 0);
    if has_dots && has_bams && has_craks && has_winds && has_dragons {
        push(&mut items, "All Types", "五门齐", 6, 1);
    }

    // --- 4 Fans ---
    if h.special.is_none()
        && h.pair.map(|p| p.is_terminal_or_honor()).unwrap_or(false)
        && h.melds.iter().all(meld_contains_terminal_or_honor)
        && !(excl
            && (has_item(&items, "All Terminals")
                || has_item(&items, "All Honors")
                || has_item(&items, "All Terminals and Honors")))
    {
        push(&mut items, "Outside Hand", "全带幺", 4, 1);
    }
    if melded_kongs == 2 && !(excl && has_item(&items, "3 Kongs")) {
        push(&mut items, "Two Melded Kongs", "双明杠", 4, 1);
    }

    // --- 2 Fans ---
    if dragon_pungs > 0
        && !(excl && (has_item(&items, "Big 3 Dragons") || has_item(&items, "Little 3 Dragons")))
    {
        push(&mut items, "Dragon Pung", "箭刻", 2, dragon_pungs as u32);
    }
    if pungs
        .iter()
        .any(|m| m.kind == TileKind::Wind(prevalent_wind))
        && !(excl && has_item(&items, "Big Four Winds"))
    {
        push(&mut items, "Prevalent Wind", "圈风刻", 2, 1);
    }
    if pungs.iter().any(|m| m.kind == TileKind::Wind(seat_wind))
        && !(excl && has_item(&items, "Big Four Winds"))
    {
        push(&mut items, "Seat Wind", "门风刻", 2, 1);
    }
    let all_chows_ok = chows.len() == 4 && (!strict_all_chows || (!has_honors && !has_terminals));
    if all_chows_ok && !(excl && has_item(&items, "3 Suited Chows")) {
        push(&mut items, "All Chows", "平和", 2, 1);
    }
    let kong_kinds: Vec<TileKind> = h
        .melds
        .iter()
        .filter(|m| m.is_kong)
        .map(|m| m.kind)
        .collect();
    let tile_hogs = (0..NUM_TILE_KINDS)
        .filter(|&i| c[i] == 4 && !kong_kinds.contains(&TileKind::from_index(i)))
        .count();
    if tile_hogs > 0 && !(excl && has_item(&items, "Quad Chow")) {
        push(&mut items, "Tile Hog", "四归一", 2, tile_hogs as u32);
    }
    if concealed_pungs == 2 {
        push(&mut items, "Two Concealed Pungs", "双暗刻", 2, 1);
    }
    if concealed_kongs == 1 && !(excl && has_item(&items, "3 Kongs")) {
        push(&mut items, "Concealed Kong", "暗杠", 2, 1);
    }

    // --- 1 Fan ---
    let pure_double_chows = count_pure_double_chows(&chows);
    if pure_double_chows > 0 && !(excl && has_item(&items, "Quad Chow")) {
        push(
            &mut items,
            "Pure Double Chow",
            "一般高",
            1,
            pure_double_chows,
        );
    }
    let mixed_double_chows = count_mixed_double_chows(&chows);
    if mixed_double_chows > 0 && !(excl && has_item(&items, "Mixed 3 Chow")) {
        push(
            &mut items,
            "Mixed Double Chow",
            "喜相逢",
            1,
            mixed_double_chows,
        );
    }
    if has_short_straight(&chows) && !(excl && has_item(&items, "Pure Straight")) {
        push(&mut items, "Short Straight", "连六", 1, 1);
    }
    if has_two_terminal_chows(&chows)
        && !(excl && (has_item(&items, "Pure Straight") || has_item(&items, "3 Suited Chows")))
    {
        push(&mut items, "Two Terminal Chows", "老少副", 1, 1);
    }
    let terminal_or_other_wind_pungs = pungs
        .iter()
        .filter(|m| {
            m.kind.is_terminal()
                || matches!(m.kind, TileKind::Wind(w) if w != seat_wind && w != prevalent_wind)
        })
        .count();
    if terminal_or_other_wind_pungs > 0
        && !(excl && (has_item(&items, "Big Four Winds") || has_item(&items, "All Terminals")))
    {
        push(
            &mut items,
            "Pung of Terminals",
            "幺九刻",
            1,
            terminal_or_other_wind_pungs as u32,
        );
    }
    if melded_kongs == 1 && !(excl && has_item(&items, "3 Kongs")) {
        push(&mut items, "Melded Kong", "明杠", 1, 1);
    }
    if present_suits == 2
        && !(excl
            && (has_item(&items, "Full Flush")
                || has_item(&items, "One Type")
                || has_item(&items, "All Honors")))
    {
        push(&mut items, "One Voided Suit", "缺一门", 1, 1);
    }
    if !has_honors
        && !(excl
            && (has_item(&items, "Full Flush")
                || has_item(&items, "All Terminals")
                || has_item(&items, "Nine Gates")
                || has_item(&items, "Upper Tiles")
                || has_item(&items, "Upper Four")
                || has_item(&items, "Lower Four")
                || has_item(&items, "All Chows")))
    {
        push(&mut items, "No Honors", "无字", 1, 1);
    }

    items
}

fn is_nine_gates(c: &HandCounts, winning_tile: Option<Tile>) -> bool {
    // Base counts: 111 2 3 4 5 6 7 8 999 (13 tiles) + 1 extra of that suit
    for suit in 0..3 {
        let base = suit * 9;
        let sum: u8 = (0..9).map(|r| c[base + r]).sum();
        if sum != 14 {
            continue;
        }
        let req = [3u8, 1, 1, 1, 1, 1, 1, 1, 3];
        let mut extra = 0u8;
        let mut ok = true;
        for r in 0..9 {
            if c[base + r] < req[r] {
                ok = false;
                break;
            }
            extra += c[base + r] - req[r];
        }
        if ok && extra == 1 {
            // If winning_tile is known, ensure it belongs to this suit (always true here)
            if let Some(wt) = winning_tile {
                return wt.kind.suit() == Some(Suit::from_index(suit));
            }
            return true;
        }
    }
    false
}

fn has_consecutive_ranks(pungs: &[&EvalMeld], count: usize) -> bool {
    let mut ranks: Vec<u8> = pungs.iter().map(|m| m.rank).collect();
    ranks.sort_unstable();
    ranks.dedup();
    if ranks.len() < count {
        return false;
    }
    ranks
        .windows(count)
        .any(|w| w.windows(2).all(|p| p[1] == p[0] + 1))
}

fn has_shifted_chows(chows: &[&EvalMeld], needed: usize) -> bool {
    let mut ranks: Vec<u8> = chows.iter().map(|m| m.rank).collect();
    ranks.sort_unstable();
    if ranks.len() < needed {
        return false;
    }
    // Check step 1 or step 2
    for step in [1u8, 2] {
        for &start in &ranks {
            if (0..needed as u8).all(|k| ranks.contains(&(start + k * step))) {
                return true;
            }
        }
    }
    false
}

fn has_pure_shifted_chows(chows: &[&EvalMeld], needed: usize) -> bool {
    for suit in Suit::ALL {
        let same: Vec<&EvalMeld> = chows
            .iter()
            .copied()
            .filter(|m| m.suit == Some(suit))
            .collect();
        if same.len() >= needed && has_shifted_chows(&same, needed) {
            return true;
        }
    }
    false
}

fn has_pure_straight(chows: &[&EvalMeld]) -> bool {
    for suit in Suit::ALL {
        let has = |r: u8| chows.iter().any(|m| m.suit == Some(suit) && m.rank == r);
        if has(1) && has(4) && has(7) {
            return true;
        }
    }
    false
}

fn has_mixed_straight(chows: &[&EvalMeld]) -> bool {
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for p in perms {
        let has = |s: usize, r: u8| {
            chows
                .iter()
                .any(|m| m.suit == Some(Suit::from_index(s)) && m.rank == r)
        };
        if has(p[0], 1) && has(p[1], 4) && has(p[2], 7) {
            return true;
        }
    }
    false
}

fn has_three_suited_terminal_chows(chows: &[&EvalMeld], pair: Option<TileKind>) -> bool {
    let Some(TileKind::Suit { suit: ps, rank: 5 }) = pair else {
        return false;
    };
    let others: Vec<Suit> = Suit::ALL.into_iter().filter(|&s| s != ps).collect();
    others.iter().all(|&s| {
        chows.iter().any(|m| m.suit == Some(s) && m.rank == 1)
            && chows.iter().any(|m| m.suit == Some(s) && m.rank == 7)
    })
}

fn has_triple_same_rank_pung(pungs: &[&EvalMeld]) -> bool {
    for rank in 1..=9 {
        if Suit::ALL
            .iter()
            .all(|&s| pungs.iter().any(|m| m.suit == Some(s) && m.rank == rank))
        {
            return true;
        }
    }
    false
}

fn has_mixed_triple_same_chow(chows: &[&EvalMeld]) -> bool {
    for rank in 1..=7 {
        if Suit::ALL
            .iter()
            .all(|&s| chows.iter().any(|m| m.suit == Some(s) && m.rank == rank))
        {
            return true;
        }
    }
    false
}

fn has_mixed_consecutive_pungs(pungs: &[&EvalMeld]) -> bool {
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for r in 1..=7 {
        for p in perms {
            let has = |s: usize, rank: u8| {
                pungs
                    .iter()
                    .any(|m| m.suit == Some(Suit::from_index(s)) && m.rank == rank)
            };
            if has(p[0], r) && has(p[1], r + 1) && has(p[2], r + 2) {
                return true;
            }
        }
    }
    false
}

fn has_mixed_shifted_chows(chows: &[&EvalMeld]) -> bool {
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for r in 1..=5 {
        for p in perms {
            let has = |s: usize, rank: u8| {
                chows
                    .iter()
                    .any(|m| m.suit == Some(Suit::from_index(s)) && m.rank == rank)
            };
            if has(p[0], r) && has(p[1], r + 1) && has(p[2], r + 2) {
                return true;
            }
        }
    }
    false
}

fn count_pure_double_chows(chows: &[&EvalMeld]) -> u32 {
    let mut pairs = 0u32;
    for s in Suit::ALL {
        for r in 1..=7 {
            let cnt = chows
                .iter()
                .filter(|m| m.suit == Some(s) && m.rank == r)
                .count();
            if cnt >= 2 {
                pairs += (cnt / 2) as u32;
            }
        }
    }
    pairs
}

fn count_mixed_double_chows(chows: &[&EvalMeld]) -> u32 {
    let mut pairs = 0u32;
    for r in 1..=7 {
        let mut counts = [0usize; 3];
        for m in chows.iter().filter(|m| m.rank == r) {
            if let Some(s) = m.suit {
                counts[s.index()] += 1;
            }
        }
        let suits_with = counts.iter().filter(|&&n| n > 0).count();
        if suits_with == 2 {
            pairs += 1;
        } else if suits_with == 3 {
            // If all 3 suits share same chow, counted as Mixed 3 Chow instead (if exclusions on)
            pairs += 1;
        }
    }
    pairs
}

fn has_short_straight(chows: &[&EvalMeld]) -> bool {
    for s in Suit::ALL {
        for r in 1..=4 {
            if chows.iter().any(|m| m.suit == Some(s) && m.rank == r)
                && chows.iter().any(|m| m.suit == Some(s) && m.rank == r + 3)
            {
                return true;
            }
        }
    }
    false
}

fn has_two_terminal_chows(chows: &[&EvalMeld]) -> bool {
    for s in Suit::ALL {
        if chows.iter().any(|m| m.suit == Some(s) && m.rank == 1)
            && chows.iter().any(|m| m.suit == Some(s) && m.rank == 7)
        {
            return true;
        }
    }
    false
}

fn meld_contains_rank(m: &EvalMeld, rank: u8) -> bool {
    if m.suit.is_none() {
        return false;
    }
    if m.is_chow {
        rank >= m.rank && rank <= m.rank + 2
    } else {
        m.rank == rank
    }
}

fn meld_contains_terminal_or_honor(m: &EvalMeld) -> bool {
    if m.suit.is_none() {
        return true;
    }
    if m.is_chow {
        m.rank == 1 || m.rank == 7
    } else {
        m.rank == 1 || m.rank == 9
    }
}

#[allow(dead_code)]
fn _dragon_exists(_d: Dragon) {}
