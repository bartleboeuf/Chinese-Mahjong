use mahjong_core::{
    ClaimDecision, ClaimOption, Dragon, GameConfig, GamePhase, HandOutcome, PlayerCommand,
    ScoringMode, Seat, Suit, Tile, TileKind, Wind, apply, new_match, score_winning_hand,
};

fn t(id: u8, kind: TileKind) -> Tile {
    Tile { id, kind }
}

fn s(suit: Suit, rank: u8) -> TileKind {
    TileKind::Suit { suit, rank }
}

#[test]
fn tile_counts_and_bankroll_conserved_in_full_match_simulation() {
    let cfg = GameConfig {
        total_rounds: 1,
        skip_seating_and_dealer_roll: true,
        ..GameConfig::default()
    };
    let mut state = new_match(cfg, 42);
    let init_total_tiles = state.config.total_tiles();
    let init_bankroll = state.total_bankroll();

    apply(&mut state, PlayerCommand::StartHand).unwrap();
    let mut steps = 0usize;
    let mut hands_finished = 0usize;
    while !matches!(state.phase, GamePhase::MatchOver { .. }) && steps < 50_000 {
        steps += 1;
        assert_eq!(state.total_tile_count(), init_total_tiles);
        assert_eq!(state.total_bankroll(), init_bankroll);

        let cmd = match &state.phase {
            GamePhase::DealerSelection { .. } => PlayerCommand::RollDealer { seat: Seat(0) },
            GamePhase::WallBreak {
                dealer_roll,
                breaker_seat,
                ..
            } => {
                if dealer_roll.is_none() {
                    PlayerCommand::RollWallBreak { seat: state.dealer }
                } else {
                    PlayerCommand::RollWallBreak {
                        seat: breaker_seat.unwrap(),
                    }
                }
            }
            GamePhase::AwaitingTurn {
                seat, can_tsumo, ..
            } => {
                if *can_tsumo {
                    PlayerCommand::Turn {
                        seat: *seat,
                        action: mahjong_core::TurnAction::DeclareSelfDrawMahjong,
                    }
                } else {
                    let tile_id = state.player(*seat).hand.last().unwrap().id;
                    PlayerCommand::Turn {
                        seat: *seat,
                        action: mahjong_core::TurnAction::Discard { tile_id },
                    }
                }
            }
            GamePhase::AwaitingClaims {
                eligible,
                responses,
                ..
            } => {
                let s = Seat::ALL
                    .into_iter()
                    .find(|&s| responses[s.index()].is_none())
                    .unwrap();
                let dec = if eligible[s.index()].contains(&ClaimOption::Mahjong) {
                    ClaimDecision::Claim(ClaimOption::Mahjong)
                } else if eligible[s.index()].contains(&ClaimOption::Pung) {
                    ClaimDecision::Claim(ClaimOption::Pung)
                } else {
                    ClaimDecision::Pass
                };
                PlayerCommand::RespondClaim {
                    seat: s,
                    decision: dec,
                }
            }
            GamePhase::HandOver { outcome } => {
                hands_finished += 1;
                if let HandOutcome::Win { deltas, .. } = outcome {
                    assert_eq!(deltas.iter().sum::<i32>(), 0);
                }
                PlayerCommand::NextHand
            }
            GamePhase::MatchOver { .. } => break,
        };
        apply(&mut state, cmd).unwrap();
    }
    assert!(matches!(state.phase, GamePhase::MatchOver { .. }));
    assert!(hands_finished >= 4);
    assert_eq!(state.total_bankroll(), init_bankroll);
}

#[test]
fn scores_big_four_winds_88_fan() {
    let hand = vec![
        t(0, TileKind::Wind(Wind::East)),
        t(1, TileKind::Wind(Wind::East)),
        t(2, TileKind::Wind(Wind::East)),
        t(3, TileKind::Wind(Wind::South)),
        t(4, TileKind::Wind(Wind::South)),
        t(5, TileKind::Wind(Wind::South)),
        t(6, TileKind::Wind(Wind::West)),
        t(7, TileKind::Wind(Wind::West)),
        t(8, TileKind::Wind(Wind::West)),
        t(9, TileKind::Wind(Wind::North)),
        t(10, TileKind::Wind(Wind::North)),
        t(11, TileKind::Wind(Wind::North)),
        t(12, s(Suit::Circles, 5)),
        t(13, s(Suit::Circles, 5)),
    ];
    let res = score_winning_hand(
        &hand,
        &[],
        &[],
        false,
        Wind::East,
        Wind::East,
        true,
        None,
        ScoringMode::AdditiveWithExclusions,
        true,
        1,
        1,
        None,
        Seat(0),
    )
    .unwrap();
    assert!(
        res.items
            .iter()
            .any(|it| it.name_en == "Big Four Winds" && it.fans == 88)
    );
}

#[test]
fn scores_thirteen_orphans_and_seven_pairs() {
    let mut id = 0u8;
    let kinds = [
        s(Suit::Circles, 1),
        s(Suit::Circles, 9),
        s(Suit::Bamboos, 1),
        s(Suit::Bamboos, 9),
        s(Suit::Characters, 1),
        s(Suit::Characters, 9),
        TileKind::Wind(Wind::East),
        TileKind::Wind(Wind::South),
        TileKind::Wind(Wind::West),
        TileKind::Wind(Wind::North),
        TileKind::Dragon(Dragon::Red),
        TileKind::Dragon(Dragon::Green),
        TileKind::Dragon(Dragon::White),
        TileKind::Dragon(Dragon::Red),
    ];
    let orphans: Vec<Tile> = kinds
        .into_iter()
        .map(|k| {
            let tile = t(id, k);
            id += 1;
            tile
        })
        .collect();
    let res = score_winning_hand(
        &orphans,
        &[],
        &[],
        true,
        Wind::East,
        Wind::East,
        false,
        Some(orphans[13]),
        ScoringMode::AdditiveWithExclusions,
        true,
        1,
        1,
        Some(Seat(1)),
        Seat(0),
    )
    .unwrap();
    assert!(res.items.iter().any(|it| it.name_en == "Thirteen Orphans"));
    assert_eq!(res.flower_fan, 1); // 0-flower compensation

    let pairs_kinds = [
        s(Suit::Circles, 1),
        s(Suit::Circles, 1),
        s(Suit::Circles, 3),
        s(Suit::Circles, 3),
        s(Suit::Bamboos, 2),
        s(Suit::Bamboos, 2),
        s(Suit::Bamboos, 6),
        s(Suit::Bamboos, 6),
        s(Suit::Characters, 5),
        s(Suit::Characters, 5),
        TileKind::Wind(Wind::East),
        TileKind::Wind(Wind::East),
        TileKind::Dragon(Dragon::White),
        TileKind::Dragon(Dragon::White),
    ];
    let pairs: Vec<Tile> = pairs_kinds
        .into_iter()
        .enumerate()
        .map(|(i, k)| t(i as u8, k))
        .collect();
    let res2 = score_winning_hand(
        &pairs,
        &[],
        &[],
        false,
        Wind::East,
        Wind::East,
        true,
        None,
        ScoringMode::AdditiveWithExclusions,
        true,
        1,
        1,
        None,
        Seat(0),
    )
    .unwrap();
    assert!(
        res2.items
            .iter()
            .any(|it| it.name_en == "Seven Pairs" && it.fans == 24)
    );
}

#[test]
fn scores_all_green_and_full_flush() {
    let green_kinds = [
        s(Suit::Bamboos, 2),
        s(Suit::Bamboos, 2),
        s(Suit::Bamboos, 2),
        s(Suit::Bamboos, 3),
        s(Suit::Bamboos, 3),
        s(Suit::Bamboos, 3),
        s(Suit::Bamboos, 4),
        s(Suit::Bamboos, 4),
        s(Suit::Bamboos, 4),
        s(Suit::Bamboos, 6),
        s(Suit::Bamboos, 6),
        TileKind::Dragon(Dragon::Green),
        TileKind::Dragon(Dragon::Green),
        TileKind::Dragon(Dragon::Green),
    ];
    let green: Vec<Tile> = green_kinds
        .into_iter()
        .enumerate()
        .map(|(i, k)| t(i as u8, k))
        .collect();
    let res = score_winning_hand(
        &green,
        &[],
        &[],
        false,
        Wind::East,
        Wind::East,
        true,
        None,
        ScoringMode::AdditiveWithExclusions,
        true,
        1,
        1,
        None,
        Seat(0),
    )
    .unwrap();
    assert!(
        res.items
            .iter()
            .any(|it| it.name_en == "All Green" && it.fans == 88)
    );
}

#[test]
fn chow_only_eligible_for_next_ccw_player() {
    let cfg = GameConfig {
        include_flowers: false,
        skip_seating_and_dealer_roll: true,
        ..GameConfig::default()
    };
    let mut state = new_match(cfg, 7);
    apply(&mut state, PlayerCommand::StartHand).unwrap();

    // Give Seat 0 a 5 Dots to discard; Seat 1 (next CCW) gets 4 & 6 Dots; Seat 2 also gets 4 & 6 Dots
    let d5 = t(200, s(Suit::Circles, 5));
    state.player_mut(Seat(0)).hand[0] = d5;
    state.player_mut(Seat(1)).hand[0] = t(201, s(Suit::Circles, 4));
    state.player_mut(Seat(1)).hand[1] = t(202, s(Suit::Circles, 6));
    state.player_mut(Seat(2)).hand[0] = t(203, s(Suit::Circles, 4));
    state.player_mut(Seat(2)).hand[1] = t(204, s(Suit::Circles, 6));

    // Clear any duplicates of 5 Dots in other seats just to be deterministic
    for s_idx in [1, 2, 3] {
        for tile in &mut state.players[s_idx].hand {
            if tile.kind == s(Suit::Circles, 5) {
                tile.kind = TileKind::Dragon(Dragon::White);
            }
        }
    }

    let eligible = mahjong_core::eligible_claims_for_discard(&state, Seat(0), d5);
    assert!(
        eligible[1]
            .iter()
            .any(|c| matches!(c, ClaimOption::Chow { start: 4 }))
    );
    assert!(
        !eligible[2]
            .iter()
            .any(|c| matches!(c, ClaimOption::Chow { .. }))
    );
    assert!(
        !eligible[3]
            .iter()
            .any(|c| matches!(c, ClaimOption::Chow { .. }))
    );
}
