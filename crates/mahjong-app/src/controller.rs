use crate::app_state::{AppState, Screen};
use crate::i18n::{self, Lang};
use mahjong_ai::{BotPolicy, Difficulty, HeuristicBot};
use mahjong_core::{
    ClaimDecision, ClaimOption, GameEvent, GamePhase, PlayerCommand, Seat, TileKind, TurnAction,
    apply, new_match,
};

pub fn set_lang(s: &mut AppState, lang: Lang) {
    s.lang = lang;
    // Immediately refresh status message in the newly selected language
    s.status_msg = match s.screen {
        Screen::Menu => i18n::msg_configure(lang).into(),
        Screen::Playing => match &s.game.phase {
            GamePhase::DealerSelection { .. } => i18n::msg_roll_dealer(lang).into(),
            GamePhase::HandOver { outcome } => match outcome {
                mahjong_core::HandOutcome::WallDraw => i18n::msg_draw(lang).into(),
                mahjong_core::HandOutcome::Win { .. } => i18n::msg_win(lang).into(),
            },
            GamePhase::AwaitingTurn { seat, .. } if *seat == s.human_seat() => {
                i18n::msg_your_turn(lang).into()
            }
            _ => {
                if let Some((ds, dt)) = s.game.last_discard {
                    let who = seat_label(s, ds);
                    let tn = i18n::tile_name(lang, dt.kind);
                    match lang {
                        Lang::En => format!("{who} discarded {tn}."),
                        Lang::Fr => format!("{who} a défaussé {tn}."),
                        Lang::Zh => format!("{who} 打出 {tn}。"),
                    }
                } else {
                    i18n::msg_east_first(lang).into()
                }
            }
        },
    };
}

pub fn start_new_match(s: &mut AppState) {
    let mut cfg = s.game.config.clone();
    cfg.skip_seating_and_dealer_roll = s.quick_start;
    let seed = s.seed_for_next_match();
    s.game = new_match(cfg, seed);
    s.selected_tile_id = None;
    s.show_guide = false;
    s.show_about = false;
    s.screen = Screen::Playing;
    if s.quick_start {
        if let Ok(events) = apply(&mut s.game, PlayerCommand::StartHand) {
            describe_events(s, &events);
        }
    } else {
        s.status_msg = i18n::msg_roll_dealer(s.lang).into();
    }
    s.next_ai_action_sec = s.now_sec + 0.45;
}

pub fn toggle_flowers(s: &mut AppState) {
    s.game.config.include_flowers = !s.game.config.include_flowers;
}

pub fn toggle_min_fan(s: &mut AppState) {
    s.game.config.min_fan = if s.game.config.min_fan == 0 { 8 } else { 0 };
}

pub fn toggle_difficulty(s: &mut AppState) {
    s.difficulty = match s.difficulty {
        Difficulty::Easy => Difficulty::Standard,
        Difficulty::Standard => Difficulty::Easy,
    };
}

pub fn toggle_quick_start(s: &mut AppState) {
    s.quick_start = !s.quick_start;
}

pub fn toggle_music(s: &mut AppState) {
    s.music_enabled = !s.music_enabled;
    crate::music::ENABLED.store(s.music_enabled, std::sync::atomic::Ordering::Relaxed);
    crate::music::set_enabled(s.music_enabled);
}

pub fn toggle_hints(s: &mut AppState) {
    s.show_hints = !s.show_hints;
}

pub fn toggle_indices(s: &mut AppState) {
    s.show_indices = !s.show_indices;
}

pub fn toggle_guo_shui(s: &mut AppState) {
    s.game.config.enable_guo_shui = !s.game.config.enable_guo_shui;
}

pub fn toggle_robbing_kong(s: &mut AppState) {
    s.game.config.enable_robbing_kong = !s.game.config.enable_robbing_kong;
}

pub fn human_roll_dealer(s: &mut AppState) {
    if let Ok(events) = apply(&mut s.game, PlayerCommand::RollDealer { seat: Seat(0) }) {
        describe_events(s, &events);
        s.next_ai_action_sec = s.now_sec + 0.45;
    }
}

pub fn human_roll_wall_break(s: &mut AppState) {
    let seat = match &s.game.phase {
        GamePhase::WallBreak {
            dealer_roll: None, ..
        } => s.game.dealer,
        GamePhase::WallBreak {
            breaker_seat: Some(b),
            breaker_roll: None,
            ..
        } => *b,
        _ => return,
    };
    if let Ok(events) = apply(&mut s.game, PlayerCommand::RollWallBreak { seat }) {
        describe_events(s, &events);
        s.next_ai_action_sec = s.now_sec + 0.45;
    }
}

pub fn human_sort_hand(s: &mut AppState) {
    s.game.player_mut(s.human_seat()).sort_hand();
    s.status_msg = i18n::msg_sorted(s.lang).into();
}

pub fn human_click_tile(s: &mut AppState, tile_id: u8) {
    let human = s.human_seat();
    let is_turn = matches!(&s.game.phase, GamePhase::AwaitingTurn { seat, .. } if *seat == human);
    if !is_turn {
        s.selected_tile_id = Some(tile_id);
        return;
    }
    if s.selected_tile_id == Some(tile_id) {
        human_discard(s, tile_id);
    } else {
        s.selected_tile_id = Some(tile_id);
    }
}

pub fn human_discard(s: &mut AppState, tile_id: u8) {
    let seat = s.human_seat();
    if let Ok(events) = apply(
        &mut s.game,
        PlayerCommand::Turn {
            seat,
            action: TurnAction::Discard { tile_id },
        },
    ) {
        s.selected_tile_id = None;
        describe_events(s, &events);
        s.next_ai_action_sec = s.now_sec + 0.42;
    }
}

pub fn human_tsumo(s: &mut AppState) {
    let seat = s.human_seat();
    if let Ok(events) = apply(
        &mut s.game,
        PlayerCommand::Turn {
            seat,
            action: TurnAction::DeclareSelfDrawMahjong,
        },
    ) {
        s.selected_tile_id = None;
        describe_events(s, &events);
    }
}

pub fn human_self_kong(s: &mut AppState, kind: TileKind) {
    let seat = s.human_seat();
    if let Ok(events) = apply(
        &mut s.game,
        PlayerCommand::Turn {
            seat,
            action: TurnAction::ConcealedKong { kind },
        },
    ) {
        s.selected_tile_id = None;
        describe_events(s, &events);
    }
}

pub fn human_added_kong(s: &mut AppState, kind: TileKind) {
    let seat = s.human_seat();
    if let Ok(events) = apply(
        &mut s.game,
        PlayerCommand::Turn {
            seat,
            action: TurnAction::AddedKong { kind },
        },
    ) {
        s.selected_tile_id = None;
        describe_events(s, &events);
    }
}

pub fn human_respond_claim(s: &mut AppState, decision: ClaimDecision) {
    let seat = s.human_seat();
    if let Ok(events) = apply(&mut s.game, PlayerCommand::RespondClaim { seat, decision }) {
        describe_events(s, &events);
        s.next_ai_action_sec = s.now_sec + 0.40;
    }
}

pub fn human_next_hand(s: &mut AppState) {
    if let Ok(events) = apply(&mut s.game, PlayerCommand::NextHand) {
        s.selected_tile_id = None;
        describe_events(s, &events);
        if s.quick_start
            && matches!(s.game.phase, GamePhase::WallBreak { .. })
            && let Ok(ev2) = apply(&mut s.game, PlayerCommand::StartHand)
        {
            describe_events(s, &ev2);
        }
        s.next_ai_action_sec = s.now_sec + 0.45;
    }
}

/// Steps AI actions when their think delay expires. Returns true if state changed.
pub fn tick_ai(s: &mut AppState, now: f64) -> bool {
    s.now_sec = now;
    if s.screen != Screen::Playing || s.show_guide {
        return false;
    }
    if now < s.next_ai_action_sec {
        return false;
    }

    let human = s.human_seat();
    let bot = HeuristicBot::new(s.difficulty);

    match s.game.phase.clone() {
        GamePhase::AwaitingTurn { seat, .. } if seat != human => {
            let action = bot.choose_turn_action(&s.game, seat);
            if let Ok(events) = apply(&mut s.game, PlayerCommand::Turn { seat, action }) {
                describe_events(s, &events);
                s.next_ai_action_sec = now + 0.42;
                return true;
            }
        }
        GamePhase::AwaitingClaims {
            tile,
            eligible,
            responses,
            ..
        } => {
            // Respond for any AI seat that hasn't answered yet
            if let Some(ai_seat) = Seat::ALL
                .into_iter()
                .find(|&seat| seat != human && responses[seat.index()].is_none())
            {
                let dec = bot.choose_claim(&s.game, ai_seat, tile, &eligible[ai_seat.index()]);
                if let Ok(events) = apply(
                    &mut s.game,
                    PlayerCommand::RespondClaim {
                        seat: ai_seat,
                        decision: dec,
                    },
                ) {
                    describe_events(s, &events);
                    s.next_ai_action_sec = now + 0.30;
                    return true;
                }
            }
        }
        _ => {}
    }

    // Keep AI from starving if a turn just switched to another AI
    if matches!(&s.game.phase, GamePhase::AwaitingClaims { responses, .. } if responses[human.index()].is_none())
    {
        // Waiting for human claim response
        return false;
    }
    false
}

fn describe_events(s: &mut AppState, events: &[GameEvent]) {
    let l = s.lang;
    for ev in events {
        match ev {
            GameEvent::DiceRolled { seat, dice } => {
                let who = seat_label(s, *seat);
                let total = dice.0 + dice.1;
                s.status_msg = match l {
                    Lang::En => format!("{who} rolled {} + {} = {total}.", dice.0, dice.1),
                    Lang::Fr => format!("{who} a lancé {} + {} = {total}.", dice.0, dice.1),
                    Lang::Zh => format!("{who} 掷出 {} + {} = {total}。", dice.0, dice.1),
                };
            }
            GameEvent::DealerChosen { seat } => {
                let who = seat_label(s, *seat);
                s.status_msg = match l {
                    Lang::En => format!("{who} is the Dealer (East)."),
                    Lang::Fr => format!("{who} est le donneur (Est)."),
                    Lang::Zh => format!("{who} 为庄家（东）。"),
                };
            }
            GameEvent::WallBroken { side, offset } => {
                let who = seat_label(s, *side);
                s.status_msg = match l {
                    Lang::En => format!("Wall broken at {who} (stack {offset})."),
                    Lang::Fr => format!("Mur ouvert chez {who} (pile {offset})."),
                    Lang::Zh => format!("从 {who} 第 {offset} 墩开牌。"),
                };
            }
            GameEvent::HandDealt => {
                let who = seat_label(s, s.game.dealer);
                s.status_msg = match l {
                    Lang::En => format!("Hand dealt — {who} discards first."),
                    Lang::Fr => format!("Distribution terminée — {who} joue en premier."),
                    Lang::Zh => format!("发牌完成 — {who} 先出牌。"),
                };
            }
            GameEvent::FlowerReplaced { seat, flower, .. } => {
                let who = seat_label(s, *seat);
                let fl = i18n::tile_name(l, flower.kind);
                s.status_msg = match l {
                    Lang::En => format!("{who} exposed {fl} and drew a replacement."),
                    Lang::Fr => format!("{who} a exposé {fl} et pioché un remplacement."),
                    Lang::Zh => format!("{who} 补花 {fl}。"),
                };
            }
            GameEvent::TileDrawn { seat, .. } => {
                if *seat == s.human_seat() {
                    s.status_msg = i18n::msg_your_turn(l).into();
                } else {
                    let who = seat_label(s, *seat);
                    s.status_msg = match l {
                        Lang::En => format!("{who} drew a tile."),
                        Lang::Fr => format!("{who} a pioché une tuile."),
                        Lang::Zh => format!("{who} 摸了一张牌。"),
                    };
                }
            }
            GameEvent::TileDiscarded { seat, tile } => {
                let who = seat_label(s, *seat);
                let tn = i18n::tile_name(l, tile.kind);
                s.status_msg = match l {
                    Lang::En => format!("{who} discarded {tn}."),
                    Lang::Fr => format!("{who} a défaussé {tn}."),
                    Lang::Zh => format!("{who} 打出 {tn}。"),
                };
            }
            GameEvent::ClaimWindowOpened { tile, .. } => {
                if let GamePhase::AwaitingClaims {
                    responses,
                    eligible,
                    robbing_kong,
                    ..
                } = &s.game.phase
                    && responses[s.human_seat().index()].is_none()
                    && !eligible[s.human_seat().index()].is_empty()
                {
                    let tn = i18n::tile_name(l, tile.kind);
                    s.status_msg = if *robbing_kong {
                        i18n::msg_rob_kong(l).into()
                    } else {
                        match l {
                            Lang::En => format!("Claim {tn}?"),
                            Lang::Fr => format!("Réclamer {tn} ?"),
                            Lang::Zh => format!("是否吃/碰/杠/和 {tn}？"),
                        }
                    };
                }
            }
            GameEvent::MeldClaimed { seat, meld } => {
                let who = seat_label(s, *seat);
                let kind_name = match (l, meld.is_kong(), meld.is_chow()) {
                    (Lang::En, true, _) => "Kong",
                    (Lang::En, false, true) => "Chow",
                    (Lang::En, false, false) => "Pung",
                    (Lang::Fr, true, _) => "Kong",
                    (Lang::Fr, false, true) => "Chow",
                    (Lang::Fr, false, false) => "Pung",
                    (Lang::Zh, true, _) => "杠",
                    (Lang::Zh, false, true) => "吃",
                    (Lang::Zh, false, false) => "碰",
                };
                s.status_msg = match l {
                    Lang::En => format!("{who} declared {kind_name}!"),
                    Lang::Fr => format!("{who} a déclaré {kind_name} !"),
                    Lang::Zh => format!("{who} {kind_name}！"),
                };
            }
            GameEvent::HandWon { .. } => {
                s.status_msg = i18n::msg_win(l).into();
            }
            GameEvent::WallExhausted => {
                s.status_msg = i18n::msg_draw(l).into();
            }
            GameEvent::DealerRotated {
                new_dealer,
                round_wind,
                ..
            } => {
                let who = seat_label(s, *new_dealer);
                let rw = i18n::wind_name(l, *round_wind);
                s.status_msg = match l {
                    Lang::En => format!("New round wind: {rw} — Dealer: {who}."),
                    Lang::Fr => format!("Nouveau vent de tour : {rw} — Donneur : {who}."),
                    Lang::Zh => format!("新风圈：{rw} — 庄家：{who}。"),
                };
            }
            GameEvent::MatchFinished { winner } => {
                let who = seat_label(s, *winner);
                s.status_msg = match l {
                    Lang::En => format!("Match complete! Winner: {who}."),
                    Lang::Fr => format!("Partie terminée ! Vainqueur : {who}."),
                    Lang::Zh => format!("对局结束！冠军：{who}。"),
                };
            }
        }
    }
}

pub fn seat_label(s: &AppState, seat: Seat) -> String {
    let wind = s.game.seat_wind(seat);
    i18n::seat_name(s.lang, seat == s.human_seat(), seat.0, wind)
}

pub fn claim_label(s: &AppState, opt: ClaimOption, tile_kind: TileKind) -> String {
    i18n::claim_label(s.lang, opt, tile_kind)
}
