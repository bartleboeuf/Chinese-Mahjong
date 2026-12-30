use mahjong_ai::{BotPolicy, Difficulty, HeuristicBot};
use mahjong_core::{GameConfig, GamePhase, HandOutcome, PlayerCommand, Seat, apply, new_match};

#[test]
fn standard_ai_completes_full_match_with_invariants() {
    let cfg = GameConfig {
        total_rounds: 1,
        skip_seating_and_dealer_roll: true,
        ..GameConfig::default()
    };
    let mut state = new_match(cfg, 12345);
    let bots = [
        HeuristicBot::new(Difficulty::Standard),
        HeuristicBot::new(Difficulty::Standard),
        HeuristicBot::new(Difficulty::Easy),
        HeuristicBot::new(Difficulty::Standard),
    ];

    let init_tiles = state.config.total_tiles();
    let init_bankroll = state.total_bankroll();
    apply(&mut state, PlayerCommand::StartHand).unwrap();

    let mut steps = 0usize;
    let mut wins = 0usize;
    let mut draws = 0usize;

    while !matches!(state.phase, GamePhase::MatchOver { .. }) && steps < 10_000 {
        steps += 1;
        assert_eq!(state.total_tile_count(), init_tiles);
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
            GamePhase::AwaitingTurn { seat, .. } => {
                let action = bots[seat.index()].choose_turn_action(&state, *seat);
                PlayerCommand::Turn {
                    seat: *seat,
                    action,
                }
            }
            GamePhase::AwaitingClaims {
                tile,
                eligible,
                responses,
                ..
            } => {
                let seat = Seat::ALL
                    .into_iter()
                    .find(|&s| responses[s.index()].is_none())
                    .unwrap();
                let dec =
                    bots[seat.index()].choose_claim(&state, seat, *tile, &eligible[seat.index()]);
                PlayerCommand::RespondClaim {
                    seat,
                    decision: dec,
                }
            }
            GamePhase::HandOver { outcome } => {
                match outcome {
                    HandOutcome::Win { deltas, .. } => {
                        wins += 1;
                        assert_eq!(deltas.iter().sum::<i32>(), 0);
                    }
                    HandOutcome::WallDraw => draws += 1,
                }
                PlayerCommand::NextHand
            }
            GamePhase::MatchOver { .. } => break,
        };
        apply(&mut state, cmd).unwrap();
    }

    assert!(matches!(state.phase, GamePhase::MatchOver { .. }));
    assert!(wins + draws >= 4);
}
