use mahjong_core::{
    ClaimDecision, ClaimOption, GameConfig, GamePhase, HandOutcome, Meld, PlayerCommand, Seat,
    Suit, Tile, TileKind, TurnAction, Wind, apply, new_match,
};

fn t(id: u8, kind: TileKind) -> Tile {
    Tile { id, kind }
}

fn circles(rank: u8) -> TileKind {
    TileKind::Suit {
        suit: Suit::Circles,
        rank,
    }
}

fn characters(rank: u8) -> TileKind {
    TileKind::Suit {
        suit: Suit::Characters,
        rank,
    }
}

fn bamboo(rank: u8) -> TileKind {
    TileKind::Suit {
        suit: Suit::Bamboos,
        rank,
    }
}

fn south() -> TileKind {
    TileKind::Wind(Wind::South)
}

/// Characters 1-9 as three chows (ids `base..base+9`).
fn characters_run(base: u8) -> Vec<Tile> {
    (1..=9u8)
        .map(|r| t(base + r - 1, characters(r)))
        .collect()
}

/// Thirteen tiles waiting on a South: Dots 1-9 (three chows), Bamboo 1-1-1, one South.
fn south_waiter(base: u8) -> Vec<Tile> {
    let mut v: Vec<Tile> = (1..=9u8).map(|r| t(base + r - 1, circles(r))).collect();
    for i in 0..3 {
        v.push(t(base + 9 + i, bamboo(1)));
    }
    v.push(t(base + 12, south()));
    v
}

fn new_state(guo_shui: bool, robbing_kong: bool) -> mahjong_core::GameState {
    let cfg = GameConfig {
        skip_seating_and_dealer_roll: true,
        enable_guo_shui: guo_shui,
        enable_robbing_kong: robbing_kong,
        ..GameConfig::default()
    };
    new_match(cfg, 7)
}

/// Seat 0 holds an exposed South pung and the fourth South in hand; seat 1 waits on South.
fn kong_scenario(robbing_kong: bool) -> mahjong_core::GameState {
    let mut state = new_state(true, robbing_kong);
    let south_kind = south();
    state.players[0].melds = vec![Meld::Pung {
        kind: south_kind,
        tiles: [
            t(20, south_kind),
            t(21, south_kind),
            t(22, south_kind),
        ],
        claimed_from: Seat(2),
        claimed_tile: t(22, south_kind),
    }];
    let mut kong_hand = vec![t(30, south_kind)];
    kong_hand.extend(characters_run(80));
    kong_hand.push(t(89, circles(1)));
    state.players[0].hand = kong_hand;
    state.players[1].hand = south_waiter(40);
    state.phase = GamePhase::AwaitingTurn {
        seat: Seat(0),
        drawn_tile: None,
        can_self_kong: Vec::new(),
        can_added_kong: vec![south_kind],
        can_tsumo: false,
    };
    state
}

#[test]
fn robbing_kong_lets_waiting_player_win_on_added_tile() {
    let mut state = kong_scenario(true);
    let south_kind = south();

    apply(
        &mut state,
        PlayerCommand::Turn {
            seat: Seat(0),
            action: TurnAction::AddedKong { kind: south_kind },
        },
    )
    .unwrap();

    match &state.phase {
        GamePhase::AwaitingClaims {
            eligible,
            robbing_kong,
            ..
        } => {
            assert!(*robbing_kong);
            assert_eq!(eligible[1], vec![ClaimOption::Mahjong]);
            assert!(eligible[2].is_empty() && eligible[3].is_empty());
        }
        other => panic!("expected robbing window, got {other:?}"),
    }

    apply(
        &mut state,
        PlayerCommand::RespondClaim {
            seat: Seat(1),
            decision: ClaimDecision::Claim(ClaimOption::Mahjong),
        },
    )
    .unwrap();

    match &state.phase {
        GamePhase::HandOver {
            outcome: HandOutcome::Win { wins, deltas },
        } => {
            assert_eq!(wins[0].winner, Seat(1));
            assert_eq!(wins[0].from, Some(Seat(0)));
            assert!(deltas[0] < 0 && deltas[1] > 0);
            assert_eq!(deltas.iter().sum::<i32>(), 0);
        }
        other => panic!("expected win, got {other:?}"),
    }
    // The robbed kong never completes, so the meld stays a plain Pung
    assert!(matches!(state.player(Seat(0)).melds[0], Meld::Pung { .. }));
}

#[test]
fn declined_robbery_completes_added_kong_and_draws_replacement() {
    let mut state = kong_scenario(true);
    let south_kind = south();

    apply(
        &mut state,
        PlayerCommand::Turn {
            seat: Seat(0),
            action: TurnAction::AddedKong { kind: south_kind },
        },
    )
    .unwrap();
    apply(
        &mut state,
        PlayerCommand::RespondClaim {
            seat: Seat(1),
            decision: ClaimDecision::Pass,
        },
    )
    .unwrap();

    assert!(matches!(
        state.phase,
        GamePhase::AwaitingTurn { seat: Seat(0), .. }
    ));
    assert!(matches!(
        state.player(Seat(0)).melds[0],
        Meld::AddedKong { .. }
    ));
    assert_eq!(state.player(Seat(0)).hand.len(), 11);
    // Passing on a winning robbery is subject to Guo Shui
    assert!(state.guo_shui[1]);
}

#[test]
fn robbing_kong_disabled_completes_kong_without_window() {
    let mut state = kong_scenario(false);
    apply(
        &mut state,
        PlayerCommand::Turn {
            seat: Seat(0),
            action: TurnAction::AddedKong { kind: south() },
        },
    )
    .unwrap();
    assert!(matches!(
        state.phase,
        GamePhase::AwaitingTurn { seat: Seat(0), .. }
    ));
    assert!(matches!(
        state.player(Seat(0)).melds[0],
        Meld::AddedKong { .. }
    ));
}

/// Seat 3 discards a South that seat 1 could win on; seat 1 passes. Seat 0 then discards a
/// South of its own. Returns the phase after that second discard.
fn second_discard_phase(guo_shui: bool) -> GamePhase {
    let mut state = new_state(guo_shui, false);
    state.players[1].hand = south_waiter(40);

    let mut seat0 = vec![t(200, south())];
    seat0.extend(characters_run(110));
    seat0.extend([t(120, circles(1)), t(121, circles(5)), t(122, circles(9))]);
    state.players[0].hand = seat0;

    let mut seat3 = vec![t(70, south())];
    seat3.extend(characters_run(90));
    seat3.extend([
        t(100, circles(2)),
        t(101, circles(4)),
        t(102, circles(6)),
        t(103, circles(8)),
    ]);
    state.players[3].hand = seat3;
    state.phase = GamePhase::AwaitingTurn {
        seat: Seat(3),
        drawn_tile: None,
        can_self_kong: Vec::new(),
        can_added_kong: Vec::new(),
        can_tsumo: false,
    };

    apply(
        &mut state,
        PlayerCommand::Turn {
            seat: Seat(3),
            action: TurnAction::Discard { tile_id: 70 },
        },
    )
    .unwrap();
    apply(
        &mut state,
        PlayerCommand::RespondClaim {
            seat: Seat(1),
            decision: ClaimDecision::Pass,
        },
    )
    .unwrap();

    // Seat 0 draws next, then discards the South
    assert!(matches!(
        state.phase,
        GamePhase::AwaitingTurn { seat: Seat(0), .. }
    ));
    apply(
        &mut state,
        PlayerCommand::Turn {
            seat: Seat(0),
            action: TurnAction::Discard { tile_id: 200 },
        },
    )
    .unwrap();
    state.phase.clone()
}

#[test]
fn guo_shui_blocks_win_on_later_discard_until_next_draw() {
    match second_discard_phase(true) {
        // No claim window: seat 1 is restricted, so it simply draws next
        GamePhase::AwaitingTurn { seat, .. } => assert_eq!(seat, Seat(1)),
        other => panic!("expected no claim window, got {other:?}"),
    }
}

#[test]
fn without_guo_shui_passed_winner_can_win_on_later_discard() {
    match second_discard_phase(false) {
        GamePhase::AwaitingClaims { eligible, .. } => {
            assert!(eligible[1].contains(&ClaimOption::Mahjong));
        }
        other => panic!("expected claim window, got {other:?}"),
    }
}
