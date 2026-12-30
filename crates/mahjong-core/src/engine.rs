use crate::config::TieBreaker;
use crate::error::RuleError;
use crate::rules::{
    can_declare_self_draw, eligible_claims_for_discard, eligible_claims_for_kong_robbery,
    legal_added_kongs, legal_concealed_kongs,
};
use crate::scoring::{score_winning_hand, settle_all_flowers_win};
use crate::setup::{
    advance_after_hand, replace_all_flowers_for_seat, roll_dealer_step, roll_wall_break_step,
    start_hand_immediately,
};
use crate::state::{
    ClaimDecision, ClaimOption, GameEvent, GamePhase, GameState, HandOutcome, Meld, PlayerCommand,
    Seat, TurnAction, WinInfo,
};
use crate::tile::{Tile, TileKind};

pub fn apply(state: &mut GameState, cmd: PlayerCommand) -> Result<Vec<GameEvent>, RuleError> {
    let events = match cmd {
        PlayerCommand::StartHand => match state.phase {
            GamePhase::DealerSelection { .. } | GamePhase::WallBreak { .. } => {
                start_hand_immediately(state)
            }
            _ => return Err(RuleError::WrongPhase("expected setup phase")),
        },
        PlayerCommand::RollDealer { seat } => match state.phase {
            GamePhase::DealerSelection { .. } => roll_dealer_step(state, seat),
            _ => return Err(RuleError::WrongPhase("expected DealerSelection")),
        },
        PlayerCommand::RollWallBreak { seat } => match state.phase {
            GamePhase::WallBreak { .. } => roll_wall_break_step(state, seat),
            _ => return Err(RuleError::WrongPhase("expected WallBreak")),
        },
        PlayerCommand::Turn { seat, action } => handle_turn(state, seat, action)?,
        PlayerCommand::RespondClaim { seat, decision } => handle_claim(state, seat, decision)?,
        PlayerCommand::NextHand => match &state.phase {
            GamePhase::HandOver { outcome } => {
                let east_won = match outcome {
                    HandOutcome::WallDraw => true,
                    HandOutcome::Win { wins, .. } => wins.iter().any(|w| w.winner == state.dealer),
                };
                advance_after_hand(state, east_won)
            }
            _ => return Err(RuleError::WrongPhase("expected HandOver")),
        },
    };
    state.history_events.extend(events.clone());
    Ok(events)
}

fn handle_turn(
    state: &mut GameState,
    seat: Seat,
    action: TurnAction,
) -> Result<Vec<GameEvent>, RuleError> {
    let active_seat = match &state.phase {
        GamePhase::AwaitingTurn { seat, .. } => *seat,
        _ => return Err(RuleError::WrongPhase("expected AwaitingTurn")),
    };
    if active_seat != seat {
        return Err(RuleError::NotYourTurn);
    }

    let mut events = Vec::new();
    match action {
        TurnAction::DeclareSelfDrawMahjong => {
            if !can_declare_self_draw(state, seat) {
                return Err(RuleError::NotWinningHand);
            }
            let p = state.player(seat);
            let winning_tile = p.hand.last().copied();
            let score = score_winning_hand(
                &p.hand,
                &p.melds,
                &p.flowers,
                state.config.include_flowers,
                state.seat_wind(seat),
                state.round_wind,
                true,
                winning_tile,
                state.config.scoring_mode,
                state.config.strict_all_chows,
                state.config.points_per_fan,
                state.config.chicken_hand_base_points,
                None,
                seat,
            )
            .ok_or(RuleError::NotWinningHand)?;
            if score.total_fan < state.config.min_fan {
                return Err(RuleError::BelowMinimumFan {
                    got: score.total_fan,
                    required: state.config.min_fan,
                });
            }
            let mut deltas = [0i32; 4];
            for &payer in &score.payers {
                deltas[payer.index()] -= score.payout_per_payer;
                deltas[seat.index()] += score.payout_per_payer;
                state.player_mut(payer).bankroll -= score.payout_per_payer;
                state.player_mut(seat).bankroll += score.payout_per_payer;
            }
            let win = WinInfo {
                winner: seat,
                winning_tile,
                from: None,
                hand_snapshot: state.player(seat).hand.clone(),
                melds_snapshot: state.player(seat).melds.clone(),
                flowers_snapshot: state.player(seat).flowers.clone(),
                score,
            };
            let outcome = HandOutcome::Win {
                wins: vec![win],
                deltas,
            };
            events.push(GameEvent::HandWon {
                outcome: outcome.clone(),
            });
            state.phase = GamePhase::HandOver { outcome };
        }
        TurnAction::ConcealedKong { kind } => {
            if !legal_concealed_kongs(state.player(seat)).contains(&kind) {
                return Err(RuleError::IllegalKong("do not hold 4 matching tiles"));
            }
            let mut taken = Vec::with_capacity(4);
            let p = state.player_mut(seat);
            let mut i = 0;
            while i < p.hand.len() && taken.len() < 4 {
                if p.hand[i].kind == kind {
                    taken.push(p.hand.remove(i));
                } else {
                    i += 1;
                }
            }
            let tiles: [_; 4] = [taken[0], taken[1], taken[2], taken[3]];
            let meld = Meld::ConcealedKong { kind, tiles };
            p.melds.push(meld.clone());
            events.push(GameEvent::MeldClaimed { seat, meld });
            draw_replacement_and_continue(state, seat, &mut events);
        }
        TurnAction::AddedKong { kind } => {
            if !legal_added_kongs(state.player(seat)).contains(&kind) {
                return Err(RuleError::IllegalKong("no matching exposed pung"));
            }
            let tile_pos = state
                .player(seat)
                .hand
                .iter()
                .position(|t| t.kind == kind)
                .ok_or(RuleError::TileNotInHand)?;
            let extra = state.player_mut(seat).hand.remove(tile_pos);

            // Robbing the Kong: other players may win on the upgraded tile before the kong completes.
            if state.config.enable_robbing_kong {
                let eligible = eligible_claims_for_kong_robbery(state, seat, extra);
                if eligible.iter().any(|v| !v.is_empty()) {
                    let mut responses = [None; 4];
                    for s in Seat::ALL {
                        if eligible[s.index()].is_empty() {
                            responses[s.index()] = Some(ClaimDecision::Pass);
                        }
                    }
                    events.push(GameEvent::ClaimWindowOpened {
                        discarder: seat,
                        tile: extra,
                    });
                    state.phase = GamePhase::AwaitingClaims {
                        discarder: seat,
                        tile: extra,
                        eligible,
                        responses,
                        robbing_kong: true,
                    };
                    return Ok(events);
                }
            }
            complete_added_kong(state, seat, extra, &mut events);
        }
        TurnAction::Discard { tile_id } => {
            let pos = state
                .player(seat)
                .hand
                .iter()
                .position(|t| t.id == tile_id)
                .ok_or(RuleError::TileNotInHand)?;
            let tile = state.player_mut(seat).hand.remove(pos);
            state.player_mut(seat).discards.push(tile);
            state.last_discard = Some((seat, tile));
            events.push(GameEvent::TileDiscarded { seat, tile });

            let eligible = eligible_claims_for_discard(state, seat, tile);
            let any_eligible = eligible.iter().any(|v| !v.is_empty());
            if any_eligible {
                let mut responses = [None; 4];
                for s in Seat::ALL {
                    if eligible[s.index()].is_empty() {
                        responses[s.index()] = Some(ClaimDecision::Pass);
                    }
                }
                events.push(GameEvent::ClaimWindowOpened {
                    discarder: seat,
                    tile,
                });
                state.phase = GamePhase::AwaitingClaims {
                    discarder: seat,
                    tile,
                    eligible,
                    responses,
                    robbing_kong: false,
                };
            } else {
                advance_to_draw(state, seat.next(), &mut events);
            }
        }
    }

    Ok(events)
}

fn handle_claim(
    state: &mut GameState,
    seat: Seat,
    decision: ClaimDecision,
) -> Result<Vec<GameEvent>, RuleError> {
    let (discarder, tile, eligible, mut responses, robbing_kong) = match &state.phase {
        GamePhase::AwaitingClaims {
            discarder,
            tile,
            eligible,
            responses,
            robbing_kong,
        } => (
            *discarder,
            *tile,
            eligible.clone(),
            *responses,
            *robbing_kong,
        ),
        _ => return Err(RuleError::WrongPhase("expected AwaitingClaims")),
    };

    if responses[seat.index()].is_some() {
        return Err(RuleError::AlreadyResponded);
    }

    if let ClaimDecision::Claim(opt) = decision
        && !eligible[seat.index()].contains(&opt)
    {
        return Err(RuleError::IllegalClaim("option not eligible for seat"));
    }

    responses[seat.index()] = Some(decision);

    // Passing on a legal win forfeits winning on discards until this seat's next draw (Guo Shui)
    if decision == ClaimDecision::Pass
        && state.config.enable_guo_shui
        && eligible[seat.index()].contains(&ClaimOption::Mahjong)
    {
        state.guo_shui[seat.index()] = true;
    }

    // Wait until all eligible players respond
    if responses.iter().any(|r| r.is_none()) {
        state.phase = GamePhase::AwaitingClaims {
            discarder,
            tile,
            eligible,
            responses,
            robbing_kong,
        };
        return Ok(Vec::new());
    }

    let mut events = Vec::new();

    // Resolve priority: Mahjong (3) > Pung/Kong (2) > Chow (1)
    let mut mahjong_claimants: Vec<Seat> = Seat::ALL
        .into_iter()
        .filter(|&s| {
            matches!(
                responses[s.index()],
                Some(ClaimDecision::Claim(ClaimOption::Mahjong))
            )
        })
        .collect();

    if !mahjong_claimants.is_empty() {
        mahjong_claimants.sort_by_key(|&s| discarder.distance_ccw(s));
        if state.config.tie_breaker == TieBreaker::ClosestCounterClockwise {
            mahjong_claimants.truncate(1);
        }
        // Move winning tile to single winner's hand so tile conservation invariant holds
        let single_winner = mahjong_claimants.len() == 1;
        if single_winner
            && let Some(pos) = state
                .player(discarder)
                .discards
                .iter()
                .rposition(|t| t.id == tile.id)
        {
            state.player_mut(discarder).discards.remove(pos);
        }
        let mut wins = Vec::new();
        let mut deltas = [0i32; 4];
        for winner in mahjong_claimants {
            if single_winner {
                state.player_mut(winner).hand.push(tile);
            }
            let mut full_hand = state.player(winner).hand.clone();
            if !single_winner {
                full_hand.push(tile);
            }
            let score = score_winning_hand(
                &full_hand,
                &state.player(winner).melds,
                &state.player(winner).flowers,
                state.config.include_flowers,
                state.seat_wind(winner),
                state.round_wind,
                false,
                Some(tile),
                state.config.scoring_mode,
                state.config.strict_all_chows,
                state.config.points_per_fan,
                state.config.chicken_hand_base_points,
                Some(discarder),
                winner,
            )
            .expect("eligible Mahjong claim must score");
            deltas[discarder.index()] -= score.payout_per_payer;
            deltas[winner.index()] += score.payout_per_payer;
            state.player_mut(discarder).bankroll -= score.payout_per_payer;
            state.player_mut(winner).bankroll += score.payout_per_payer;
            wins.push(WinInfo {
                winner,
                winning_tile: Some(tile),
                from: Some(discarder),
                hand_snapshot: full_hand,
                melds_snapshot: state.player(winner).melds.clone(),
                flowers_snapshot: state.player(winner).flowers.clone(),
                score,
            });
        }
        let outcome = HandOutcome::Win { wins, deltas };
        events.push(GameEvent::HandWon {
            outcome: outcome.clone(),
        });
        state.phase = GamePhase::HandOver { outcome };
        return Ok(events);
    }

    // Robbing the Kong: nobody won on the tile, so the Added Kong completes.
    if robbing_kong {
        complete_added_kong(state, discarder, tile, &mut events);
        return Ok(events);
    }

    // Best non-Mahjong claim
    let best = Seat::ALL
        .into_iter()
        .filter_map(|s| match responses[s.index()] {
            Some(ClaimDecision::Claim(opt)) => Some((s, opt)),
            _ => None,
        })
        .max_by_key(|&(s, opt)| (opt.priority(), 4 - discarder.distance_ccw(s)));

    let Some((claimant, opt)) = best else {
        // Everyone passed -> next player draws
        advance_to_draw(state, discarder.next(), &mut events);
        return Ok(events);
    };

    // Remove claimed tile from discarder's discard pool
    if let Some(pos) = state
        .player(discarder)
        .discards
        .iter()
        .rposition(|t| t.id == tile.id)
    {
        state.player_mut(discarder).discards.remove(pos);
    }
    state.last_discard = None;

    match opt {
        ClaimOption::ExposedKong => {
            let taken = remove_matching_kind(state, claimant, tile.kind, 3);
            let meld = Meld::ExposedKong {
                kind: tile.kind,
                tiles: [taken[0], taken[1], taken[2], tile],
                claimed_from: discarder,
                claimed_tile: tile,
            };
            state.player_mut(claimant).melds.push(meld.clone());
            events.push(GameEvent::MeldClaimed {
                seat: claimant,
                meld,
            });
            draw_replacement_and_continue(state, claimant, &mut events);
        }
        ClaimOption::Pung => {
            let taken = remove_matching_kind(state, claimant, tile.kind, 2);
            let meld = Meld::Pung {
                kind: tile.kind,
                tiles: [taken[0], taken[1], tile],
                claimed_from: discarder,
                claimed_tile: tile,
            };
            state.player_mut(claimant).melds.push(meld.clone());
            events.push(GameEvent::MeldClaimed {
                seat: claimant,
                meld,
            });
            state.phase = GamePhase::AwaitingTurn {
                seat: claimant,
                drawn_tile: None,
                can_self_kong: legal_concealed_kongs(state.player(claimant)),
                can_added_kong: legal_added_kongs(state.player(claimant)),
                can_tsumo: false,
            };
        }
        ClaimOption::Chow { start } => {
            let TileKind::Suit { suit, rank } = tile.kind else {
                unreachable!()
            };
            let mut chow_tiles = Vec::with_capacity(3);
            for r in start..=start + 2 {
                if r == rank {
                    chow_tiles.push(tile);
                } else {
                    let target = TileKind::Suit { suit, rank: r };
                    let t = remove_matching_kind(state, claimant, target, 1)[0];
                    chow_tiles.push(t);
                }
            }
            let meld = Meld::Chow {
                suit,
                start,
                tiles: [chow_tiles[0], chow_tiles[1], chow_tiles[2]],
                claimed_from: discarder,
                claimed_tile: tile,
            };
            state.player_mut(claimant).melds.push(meld.clone());
            events.push(GameEvent::MeldClaimed {
                seat: claimant,
                meld,
            });
            state.phase = GamePhase::AwaitingTurn {
                seat: claimant,
                drawn_tile: None,
                can_self_kong: legal_concealed_kongs(state.player(claimant)),
                can_added_kong: legal_added_kongs(state.player(claimant)),
                can_tsumo: false,
            };
        }
        ClaimOption::Mahjong => unreachable!(),
    }

    Ok(events)
}

/// Upgrades the exposed Pung matching `extra` to an Added Kong, then draws the replacement tile.
fn complete_added_kong(
    state: &mut GameState,
    seat: Seat,
    extra: Tile,
    events: &mut Vec<GameEvent>,
) {
    let kind = extra.kind;
    let p = state.player_mut(seat);
    let meld_pos = p
        .melds
        .iter()
        .position(|m| matches!(m, Meld::Pung { kind: k, .. } if *k == kind))
        .expect("added kong requires an exposed pung");
    let upgraded = match &p.melds[meld_pos] {
        Meld::Pung {
            tiles,
            claimed_from,
            ..
        } => Meld::AddedKong {
            kind,
            tiles: [tiles[0], tiles[1], tiles[2], extra],
            original_from: *claimed_from,
        },
        _ => unreachable!(),
    };
    p.melds[meld_pos] = upgraded.clone();
    events.push(GameEvent::MeldClaimed {
        seat,
        meld: upgraded,
    });
    draw_replacement_and_continue(state, seat, events);
}

fn remove_matching_kind(
    state: &mut GameState,
    seat: Seat,
    kind: TileKind,
    count: usize,
) -> Vec<crate::tile::Tile> {
    let mut out = Vec::with_capacity(count);
    let hand = &mut state.player_mut(seat).hand;
    let mut i = 0;
    while i < hand.len() && out.len() < count {
        if hand[i].kind == kind {
            out.push(hand.remove(i));
        } else {
            i += 1;
        }
    }
    out
}

fn advance_to_draw(state: &mut GameState, seat: Seat, events: &mut Vec<GameEvent>) {
    // Drawing ends any Guo Shui restriction for this seat
    state.guo_shui[seat.index()] = false;
    let reserve = state.config.dead_wall_min_reserve;
    let Some(mut tile) = state.wall.draw_live(reserve) else {
        events.push(GameEvent::WallExhausted);
        state.phase = GamePhase::HandOver {
            outcome: HandOutcome::WallDraw,
        };
        return;
    };

    // Handle Flower/Season replacement chain immediately upon drawing
    while tile.kind.is_flower_or_season() {
        state.player_mut(seat).flowers.push(tile);
        let replacement = state.wall.draw_dead();
        events.push(GameEvent::FlowerReplaced {
            seat,
            flower: tile,
            replacement,
        });
        if state.config.include_flowers && state.player(seat).flowers.len() == 8 {
            let outcome = settle_all_flowers_win(state, seat);
            events.push(GameEvent::HandWon {
                outcome: outcome.clone(),
            });
            state.phase = GamePhase::HandOver { outcome };
            return;
        }
        let Some(rep) = replacement else {
            events.push(GameEvent::WallExhausted);
            state.phase = GamePhase::HandOver {
                outcome: HandOutcome::WallDraw,
            };
            return;
        };
        tile = rep;
    }

    state.player_mut(seat).hand.push(tile);
    events.push(GameEvent::TileDrawn { seat, tile });

    let can_self_kong = legal_concealed_kongs(state.player(seat));
    let can_added_kong = legal_added_kongs(state.player(seat));
    let can_tsumo = can_declare_self_draw(state, seat);
    state.phase = GamePhase::AwaitingTurn {
        seat,
        drawn_tile: Some(tile),
        can_self_kong,
        can_added_kong,
        can_tsumo,
    };
}

fn draw_replacement_and_continue(state: &mut GameState, seat: Seat, events: &mut Vec<GameEvent>) {
    state.guo_shui[seat.index()] = false;
    let Some(tile) = state.wall.draw_dead() else {
        events.push(GameEvent::WallExhausted);
        state.phase = GamePhase::HandOver {
            outcome: HandOutcome::WallDraw,
        };
        return;
    };
    state.player_mut(seat).hand.push(tile);
    replace_all_flowers_for_seat(state, seat, events);
    if state.config.include_flowers && state.player(seat).flowers.len() == 8 {
        let outcome = settle_all_flowers_win(state, seat);
        events.push(GameEvent::HandWon {
            outcome: outcome.clone(),
        });
        state.phase = GamePhase::HandOver { outcome };
        return;
    }
    let last_drawn = state.player(seat).hand.last().copied();
    if let Some(t) = last_drawn {
        events.push(GameEvent::TileDrawn { seat, tile: t });
    }
    let can_self_kong = legal_concealed_kongs(state.player(seat));
    let can_added_kong = legal_added_kongs(state.player(seat));
    let can_tsumo = can_declare_self_draw(state, seat);
    state.phase = GamePhase::AwaitingTurn {
        seat,
        drawn_tile: last_drawn,
        can_self_kong,
        can_added_kong,
        can_tsumo,
    };
}
