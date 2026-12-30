use crate::config::{DealingMode, GameConfig};
use crate::state::{GameEvent, GamePhase, GameState, PlayerState, Seat, SimpleRng, WallState};
use crate::tile::{Wind, build_deck};

pub fn new_match(config: GameConfig, seed: u64) -> GameState {
    let mut rng = SimpleRng::new(seed);
    let dealer = Seat(0);
    let players = [
        PlayerState::new(Seat(0), Wind::East, config.starting_bankroll),
        PlayerState::new(Seat(1), Wind::South, config.starting_bankroll),
        PlayerState::new(Seat(2), Wind::West, config.starting_bankroll),
        PlayerState::new(Seat(3), Wind::North, config.starting_bankroll),
    ];

    let mut deck = build_deck(config.include_flowers);
    rng.shuffle(&mut deck);
    let wall_len = config.wall_stacks_per_side();

    let phase = if config.skip_seating_and_dealer_roll {
        GamePhase::WallBreak {
            dealer_roll: None,
            breaker_seat: None,
            breaker_roll: None,
        }
    } else {
        GamePhase::DealerSelection { rolls: [None; 4] }
    };

    GameState {
        config,
        rng,
        players,
        dealer,
        round_wind: Wind::East,
        round_index: 0,
        hands_in_round: 0,
        hand_number: 1,
        wall: WallState::new(deck, wall_len),
        phase,
        last_discard: None,
        last_dice: None,
        guo_shui: [false; 4],
        history_events: Vec::new(),
    }
}

/// Immediately sets up and deals a ready-to-play hand (useful for Quick Play & tests).
pub fn start_hand_immediately(state: &mut GameState) -> Vec<GameEvent> {
    let mut events = Vec::new();
    prepare_fresh_wall(state);
    let d1 = state.rng.roll_pair();
    let sum1 = (d1.0 + d1.1) as usize;
    let breaker = Seat(((state.dealer.0 as usize) + sum1 - 1) as u8 % 4);
    let d2 = state.rng.roll_pair();
    let offset = sum1 + (d2.0 + d2.1) as usize;

    state.last_dice = Some((breaker, d2));
    state.wall.break_side = Some(breaker);
    state.wall.break_offset = offset;
    events.push(GameEvent::DiceRolled {
        seat: state.dealer,
        dice: d1,
    });
    events.push(GameEvent::DiceRolled {
        seat: breaker,
        dice: d2,
    });
    events.push(GameEvent::WallBroken {
        side: breaker,
        offset,
    });

    deal_opening_hands(state, &mut events);
    events
}

pub fn prepare_fresh_wall(state: &mut GameState) {
    let mut deck = build_deck(state.config.include_flowers);
    state.rng.shuffle(&mut deck);
    let wall_len = state.config.wall_stacks_per_side();
    state.wall = WallState::new(deck, wall_len);
    state.last_discard = None;
    state.guo_shui = [false; 4];
    for seat in Seat::ALL {
        let wind = state.seat_wind(seat);
        state.player_mut(seat).reset_for_new_hand(wind);
    }
}

pub fn roll_dealer_step(state: &mut GameState, seat: Seat) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let dice = state.rng.roll_pair();
    state.last_dice = Some((seat, dice));
    events.push(GameEvent::DiceRolled { seat, dice });

    // Traditional rule: chosen host rolls once and counts CCW from self to pick East.
    let total = (dice.0 + dice.1) as usize;
    let dealer = Seat(((seat.0 as usize) + total - 1) as u8 % 4);
    state.dealer = dealer;
    for s in Seat::ALL {
        let w = state.seat_wind(s);
        state.player_mut(s).wind = w;
    }
    events.push(GameEvent::DealerChosen { seat: dealer });
    state.phase = GamePhase::WallBreak {
        dealer_roll: None,
        breaker_seat: None,
        breaker_roll: None,
    };
    events
}

pub fn roll_wall_break_step(state: &mut GameState, seat: Seat) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let (dealer_roll, breaker_seat) = match state.phase {
        GamePhase::WallBreak {
            dealer_roll,
            breaker_seat,
            ..
        } => (dealer_roll, breaker_seat),
        _ => return events,
    };

    if dealer_roll.is_none() {
        let d1 = state.rng.roll_pair();
        let sum1 = (d1.0 + d1.1) as usize;
        let breaker = Seat(((state.dealer.0 as usize) + sum1 - 1) as u8 % 4);
        state.last_dice = Some((seat, d1));
        events.push(GameEvent::DiceRolled { seat, dice: d1 });
        state.phase = GamePhase::WallBreak {
            dealer_roll: Some(d1),
            breaker_seat: Some(breaker),
            breaker_roll: None,
        };
    } else if let (Some(d1), Some(breaker)) = (dealer_roll, breaker_seat) {
        let d2 = state.rng.roll_pair();
        let offset = (d1.0 + d1.1 + d2.0 + d2.1) as usize;
        state.last_dice = Some((breaker, d2));
        state.wall.break_side = Some(breaker);
        state.wall.break_offset = offset;
        events.push(GameEvent::DiceRolled {
            seat: breaker,
            dice: d2,
        });
        events.push(GameEvent::WallBroken {
            side: breaker,
            offset,
        });
        deal_opening_hands(state, &mut events);
    }
    events
}

/// Deals 12 tiles in sets of 4, then East takes 2 (14) and others take 1 (13),
/// and replaces any Flower/Season tiles from the Dead Wall.
pub fn deal_opening_hands(state: &mut GameState, events: &mut Vec<GameEvent>) {
    let reserve = state.config.dead_wall_min_reserve;
    let dealer = state.dealer;

    // 3 rounds of 4 tiles each
    for _ in 0..3 {
        for step in 0..4 {
            let seat = Seat((dealer.0 + step) % 4);
            for _ in 0..4 {
                if let Some(tile) = state.wall.draw_live(reserve) {
                    state.player_mut(seat).hand.push(tile);
                }
            }
        }
    }

    // Final deal: East gets 2, others get 1
    match state.config.dealing_mode {
        DealingMode::Fast => {
            for _ in 0..2 {
                if let Some(tile) = state.wall.draw_live(reserve) {
                    state.player_mut(dealer).hand.push(tile);
                }
            }
            for step in 1..4 {
                let seat = Seat((dealer.0 + step) % 4);
                if let Some(tile) = state.wall.draw_live(reserve) {
                    state.player_mut(seat).hand.push(tile);
                }
            }
        }
        DealingMode::Alternating => {
            for step in 0..4 {
                let seat = Seat((dealer.0 + step) % 4);
                if let Some(tile) = state.wall.draw_live(reserve) {
                    state.player_mut(seat).hand.push(tile);
                }
            }
            if let Some(tile) = state.wall.draw_live(reserve) {
                state.player_mut(dealer).hand.push(tile);
            }
        }
    }

    events.push(GameEvent::HandDealt);

    // Replace Flower/Season tiles starting from East counter-clockwise
    for step in 0..4 {
        let seat = Seat((dealer.0 + step) % 4);
        replace_all_flowers_for_seat(state, seat, events);
        state.player_mut(seat).sort_hand();
    }

    // Check immediate 8-flower instant win (rare but handled cleanly)
    for step in 0..4 {
        let seat = Seat((dealer.0 + step) % 4);
        if state.config.include_flowers && state.player(seat).flowers.len() == 8 {
            let outcome = crate::scoring::settle_all_flowers_win(state, seat);
            events.push(GameEvent::HandWon {
                outcome: outcome.clone(),
            });
            state.phase = GamePhase::HandOver { outcome };
            return;
        }
    }

    let can_self_kong = crate::rules::legal_concealed_kongs(state.player(dealer));
    let can_tsumo = crate::rules::can_declare_self_draw(state, dealer);
    state.phase = GamePhase::AwaitingTurn {
        seat: dealer,
        drawn_tile: state.player(dealer).hand.last().copied(),
        can_self_kong,
        can_added_kong: Vec::new(),
        can_tsumo,
    };
}

/// Exposes any flowers/seasons in a player's hand and draws replacement tiles from the Dead Wall.
pub fn replace_all_flowers_for_seat(
    state: &mut GameState,
    seat: Seat,
    events: &mut Vec<GameEvent>,
) {
    loop {
        let pos = state
            .player(seat)
            .hand
            .iter()
            .position(|t| t.kind.is_flower_or_season());
        let Some(idx) = pos else {
            break;
        };
        let flower = state.player_mut(seat).hand.remove(idx);
        state.player_mut(seat).flowers.push(flower);
        let replacement = state.wall.draw_dead();
        if let Some(rep) = replacement {
            state.player_mut(seat).hand.push(rep);
        }
        events.push(GameEvent::FlowerReplaced {
            seat,
            flower,
            replacement,
        });
    }
}

pub fn advance_after_hand(state: &mut GameState, east_kept_deal: bool) -> Vec<GameEvent> {
    let mut events = Vec::new();
    if !east_kept_deal {
        state.dealer = state.dealer.next();
        state.hands_in_round += 1;
        if state.hands_in_round >= 4 {
            state.hands_in_round = 0;
            state.round_index += 1;
            if state.round_index >= state.config.total_rounds {
                let scores = [
                    state.players[0].bankroll,
                    state.players[1].bankroll,
                    state.players[2].bankroll,
                    state.players[3].bankroll,
                ];
                let mut best = Seat(0);
                for s in Seat::ALL {
                    if scores[s.index()] > scores[best.index()] {
                        best = s;
                    }
                }
                state.phase = GamePhase::MatchOver {
                    final_scores: scores,
                    winner: best,
                };
                events.push(GameEvent::MatchFinished { winner: best });
                return events;
            }
            state.round_wind = state.round_wind.next();
        }
        events.push(GameEvent::DealerRotated {
            new_dealer: state.dealer,
            round_wind: state.round_wind,
            round_index: state.round_index,
        });
    }
    state.hand_number += 1;
    prepare_fresh_wall(state);
    state.phase = GamePhase::WallBreak {
        dealer_roll: None,
        breaker_seat: None,
        breaker_roll: None,
    };
    events
}
