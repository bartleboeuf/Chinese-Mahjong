use crate::app_state::{AppState, Screen};
use crate::controller;
use crate::i18n;
use crate::theme::{
    FELT_BG, FELT_BORDER, FELT_INNER, GOLD, GOLD_DIM, PANEL_BG, PANEL_BORDER, TEXT_LIGHT,
    TEXT_MUTED, rgba, ts,
};
use crate::tiles::{render_tile_back, render_tile_face};
use crate::views::scoring::view_hand_over_overlay;
use crate::views::widgets::{BtnKind, badge, button, lang_switcher};
use mahjong_core::{
    ClaimDecision, ClaimOption, GamePhase, Meld, Seat, Tile, counts_from_tiles, winning_waits,
};
use rune::{Cursor, El, col, el, row, spacer, text};

pub fn view_table(s: &AppState) -> El {
    let top_bar = view_top_bar(s);

    let middle = row()
        .w_full()
        .grow(1.0)
        .px(16.0)
        .py(6.0)
        .gap(12.0)
        .center()
        .child(view_side_ai(s, Seat(3)))
        .child(view_center_area(s).grow(1.0))
        .child(view_side_ai(s, Seat(1)));

    let top_ai = view_top_ai(s, Seat(2));
    let action_bar = view_action_bar(s);
    let human_area = view_human_area(s);

    let mut page = col()
        .w_full()
        .h_full()
        .fill(FELT_BG)
        .gap(6.0)
        .child(top_bar)
        .child(top_ai)
        .child(middle)
        .child(action_bar)
        .child(human_area);

    if matches!(
        &s.game.phase,
        GamePhase::HandOver { .. } | GamePhase::MatchOver { .. }
    ) {
        page = page.child(view_hand_over_overlay(s));
    }

    page
}

fn view_top_bar(s: &AppState) -> El {
    let l = s.lang;
    let g = &s.game;
    let live = g.wall.remaining_live(g.config.dead_wall_min_reserve);
    let total = g.wall.remaining_total();
    row()
        .w_full()
        .px(16.0)
        .py(8.0)
        .fill(PANEL_BG)
        .border(1.0, PANEL_BORDER)
        .gap(10.0)
        .center()
        .child(
            text(i18n::round_header(l, g.round_wind, g.hand_number))
                .font(ts(13.5, 600.0))
                .color(GOLD),
        )
        .child(badge(
            i18n::wall_label(l, live, total),
            rgba(255, 255, 255, 0.08),
            TEXT_LIGHT,
        ))
        .child(spacer())
        .child(
            text(s.status_msg.clone())
                .font(ts(12.5, 500.0))
                .color(TEXT_LIGHT),
        )
        .child(spacer())
        .child(
            button("btn-top-guide", i18n::btn_guide(l), BtnKind::Subtle)
                .py(5.0)
                .on_press(|s: &mut AppState| s.show_guide = true),
        )
        .child(
            button("btn-top-menu", i18n::btn_menu(l), BtnKind::Subtle)
                .py(5.0)
                .on_press(|s: &mut AppState| s.screen = Screen::Menu),
        )
        .child(lang_switcher(l))
}

fn seat_header(s: &AppState, seat: Seat) -> El {
    let l = s.lang;
    let p = s.game.player(seat);
    let wind = s.game.seat_wind(seat);
    let active = is_active_seat(s, seat);
    let is_dealer = s.game.dealer == seat;
    let border_c = if active { GOLD } else { PANEL_BORDER };
    let bg = if active {
        rgba(232, 194, 92, 0.16)
    } else {
        rgba(0, 0, 0, 0.25)
    };
    let name = i18n::seat_name(l, seat == s.human_seat(), seat.0, wind);
    let mut r = row()
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .radius(8.0)
        .fill(bg)
        .border(1.0, border_c)
        .center()
        .child(text(name).font(ts(12.0, 600.0)).color(TEXT_LIGHT))
        .child(
            text(format!("{} {}", p.bankroll, i18n::pts_unit(l)))
                .font(ts(11.5, 500.0))
                .color(GOLD),
        );
    if is_dealer {
        r = r.child(badge(i18n::dealer_badge(l), GOLD, rgba(20, 24, 22, 1.0)));
    }
    r
}

fn is_active_seat(s: &AppState, seat: Seat) -> bool {
    match &s.game.phase {
        GamePhase::AwaitingTurn { seat: active, .. } => *active == seat,
        GamePhase::AwaitingClaims {
            responses,
            eligible,
            ..
        } => responses[seat.index()].is_none() && !eligible[seat.index()].is_empty(),
        _ => false,
    }
}

fn render_meld_compact(meld: &Meld, w: f32, h: f32, show_idx: bool) -> El {
    let mut r = row()
        .gap(1.5)
        .padding(2.0)
        .radius(4.0)
        .fill(rgba(0, 0, 0, 0.25));
    for (i, t) in meld.tiles().iter().enumerate() {
        if meld.is_concealed() && (i == 0 || i == 3) {
            r = r.child(render_tile_back(w, h));
        } else {
            r = r.child(render_tile_face(t.kind, w, h, false, show_idx));
        }
    }
    r
}

fn render_flowers(tiles: &[Tile], w: f32, h: f32) -> El {
    let mut r = row().gap(2.0);
    for t in tiles {
        r = r.child(render_tile_face(t.kind, w, h, false, false));
    }
    r
}

fn view_top_ai(s: &AppState, seat: Seat) -> El {
    let p = s.game.player(seat);
    let mut hand_row = row().gap(2.0).center();
    for _ in 0..p.hand.len() {
        hand_row = hand_row.child(render_tile_back(22.0, 31.0));
    }
    let mut melds_row = row().gap(6.0);
    for m in &p.melds {
        melds_row = melds_row.child(render_meld_compact(m, 22.0, 31.0, false));
    }
    col()
        .w_full()
        .gap(4.0)
        .center()
        .child(
            row()
                .gap(8.0)
                .center()
                .child(seat_header(s, seat))
                .child(render_flowers(&p.flowers, 20.0, 28.0)),
        )
        .child(row().gap(10.0).center().child(hand_row).child(melds_row))
}

fn view_side_ai(s: &AppState, seat: Seat) -> El {
    let p = s.game.player(seat);
    let mut melds_col = col().gap(4.0).center();
    for m in &p.melds {
        melds_col = melds_col.child(render_meld_compact(m, 20.0, 28.0, false));
    }
    col()
        .w(176.0)
        .padding(10.0)
        .gap(8.0)
        .radius(12.0)
        .fill(rgba(0, 0, 0, 0.16))
        .border(1.0, FELT_BORDER)
        .center()
        .child(seat_header(s, seat))
        .child(
            row()
                .gap(4.0)
                .center()
                .child(render_tile_back(24.0, 34.0))
                .child(
                    text(format!("× {}", p.hand.len()))
                        .font(ts(13.0, 600.0))
                        .color(TEXT_LIGHT),
                ),
        )
        .child(melds_col)
        .child(render_flowers(&p.flowers, 20.0, 28.0))
}

fn view_discard_pool(s: &AppState, seat: Seat, max_per_row: usize) -> El {
    let p = s.game.player(seat);
    let last_id = s
        .game
        .last_discard
        .and_then(|(ds, dt)| if ds == seat { Some(dt.id) } else { None });
    let mut pool = col().gap(3.0).center();
    if p.discards.is_empty() {
        return pool.child(
            text(i18n::discards_label(s.lang, s.game.seat_wind(seat)))
                .font(ts(10.5, 500.0))
                .color(TEXT_MUTED),
        );
    }
    for chunk in p.discards.chunks(max_per_row) {
        let mut r = row().gap(3.0);
        for t in chunk {
            let hl = last_id == Some(t.id);
            r = r.child(render_tile_face(t.kind, 27.0, 37.0, hl, s.show_indices));
        }
        pool = pool.child(r);
    }
    pool
}

fn view_center_area(s: &AppState) -> El {
    let l = s.lang;
    let g = &s.game;
    let dice_info = match g.last_dice {
        Some((seat, (a, b))) => i18n::dice_label(l, g.seat_wind(seat), a, b),
        None => i18n::dice_none(l).into(),
    };

    let hub = col()
        .px(18.0)
        .py(10.0)
        .gap(4.0)
        .radius(12.0)
        .fill(PANEL_BG)
        .border(1.5, GOLD_DIM)
        .center()
        .child(text(g.round_wind.zh()).font(ts(26.0, 700.0)).color(GOLD))
        .child(
            text(i18n::round_hub_label(l, g.round_wind))
                .font(ts(11.0, 600.0))
                .color(TEXT_LIGHT),
        )
        .child(text(dice_info).font(ts(10.5, 500.0)).color(TEXT_MUTED));

    col()
        .padding(14.0)
        .gap(10.0)
        .radius(16.0)
        .fill(FELT_INNER)
        .border(1.5, FELT_BORDER)
        .center()
        .child(view_discard_pool(s, Seat(2), 10))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center()
                .child(view_discard_pool(s, Seat(3), 5).grow(1.0))
                .child(hub)
                .child(view_discard_pool(s, Seat(1), 5).grow(1.0)),
        )
        .child(view_discard_pool(s, Seat(0), 10))
}

fn view_action_bar(s: &AppState) -> El {
    let l = s.lang;
    let human = s.human_seat();
    let mut bar = row().w_full().h(44.0).gap(10.0).center();

    match &s.game.phase {
        GamePhase::DealerSelection { .. } => {
            bar = bar.child(
                button(
                    "btn-roll-dealer",
                    i18n::btn_roll_dealer(l),
                    BtnKind::Primary,
                )
                .on_press(controller::human_roll_dealer),
            );
        }
        GamePhase::WallBreak {
            dealer_roll,
            breaker_seat,
            ..
        } => {
            let label = if dealer_roll.is_none() {
                i18n::btn_dealer_roll(l).to_string()
            } else {
                let name = breaker_seat
                    .map(|b| controller::seat_label(s, b))
                    .unwrap_or_default();
                i18n::btn_breaker_roll(l, &name)
            };
            bar = bar
                .child(
                    button("btn-roll-break", label, BtnKind::Primary)
                        .on_press(controller::human_roll_wall_break),
                )
                .child(
                    button("btn-skip-deal", i18n::btn_skip_deal(l), BtnKind::Subtle).on_press(
                        |s: &mut AppState| {
                            let _ = mahjong_core::apply(
                                &mut s.game,
                                mahjong_core::PlayerCommand::StartHand,
                            );
                        },
                    ),
                );
        }
        GamePhase::AwaitingTurn {
            seat,
            can_tsumo,
            can_self_kong,
            can_added_kong,
            ..
        } if *seat == human => {
            if *can_tsumo {
                bar = bar.child(
                    button("btn-tsumo", i18n::btn_tsumo(l), BtnKind::Danger)
                        .on_press(controller::human_tsumo),
                );
            }
            for &k in can_self_kong {
                bar = bar.child(
                    button(
                        format!("btn-skong-{}", k.short_code()),
                        i18n::btn_self_kong(l, &k.short_code()),
                        BtnKind::Primary,
                    )
                    .on_press(move |s: &mut AppState| controller::human_self_kong(s, k)),
                );
            }
            for &k in can_added_kong {
                bar = bar.child(
                    button(
                        format!("btn-akong-{}", k.short_code()),
                        i18n::btn_added_kong(l, &k.short_code()),
                        BtnKind::Primary,
                    )
                    .on_press(move |s: &mut AppState| controller::human_added_kong(s, k)),
                );
            }
            if let Some(tid) = s.selected_tile_id {
                bar = bar.child(
                    button(
                        "btn-discard-sel",
                        i18n::btn_discard_selected(l),
                        BtnKind::Primary,
                    )
                    .on_press(move |s: &mut AppState| controller::human_discard(s, tid)),
                );
            }
        }
        GamePhase::AwaitingClaims {
            tile,
            eligible,
            responses,
            ..
        } if responses[human.index()].is_none() && !eligible[human.index()].is_empty() => {
            bar = bar.child(
                row()
                    .gap(6.0)
                    .center()
                    .child(
                        text(i18n::claim_prefix(l))
                            .font(ts(12.5, 600.0))
                            .color(GOLD),
                    )
                    .child(render_tile_face(
                        tile.kind,
                        26.0,
                        35.0,
                        true,
                        s.show_indices,
                    )),
            );
            for (idx, &opt) in eligible[human.index()].iter().enumerate() {
                let kind = match opt {
                    ClaimOption::Mahjong => BtnKind::Danger,
                    _ => BtnKind::Primary,
                };
                let label = controller::claim_label(s, opt, tile.kind);
                bar = bar.child(button(format!("btn-claim-{idx}"), label, kind).on_press(
                    move |s: &mut AppState| {
                        controller::human_respond_claim(s, ClaimDecision::Claim(opt));
                    },
                ));
            }
            bar = bar.child(
                button("btn-claim-pass", i18n::btn_pass(l), BtnKind::Subtle).on_press(
                    |s: &mut AppState| {
                        controller::human_respond_claim(s, ClaimDecision::Pass);
                    },
                ),
            );
        }
        _ => {}
    }

    bar
}

fn view_human_area(s: &AppState) -> El {
    let l = s.lang;
    let human = s.human_seat();
    let p = s.game.player(human);
    let drawn_id = match &s.game.phase {
        GamePhase::AwaitingTurn {
            seat,
            drawn_tile: Some(t),
            ..
        } if *seat == human => Some(t.id),
        _ => None,
    };

    let wait_hint = if s.show_hints && p.hand.len() % 3 == 1 {
        let waits = winning_waits(&counts_from_tiles(&p.hand), p.melds.len());
        if !waits.is_empty() {
            let names: Vec<String> = waits.iter().take(6).map(|k| k.short_code()).collect();
            Some(i18n::tenpai_label(l, &names.join(", ")))
        } else {
            None
        }
    } else {
        None
    };

    let mut header = row()
        .w_full()
        .px(20.0)
        .gap(10.0)
        .center()
        .child(seat_header(s, human))
        .child(render_flowers(&p.flowers, 24.0, 33.0))
        .child(spacer());

    if let Some(hint) = wait_hint {
        header = header.child(badge(hint, rgba(232, 194, 92, 0.22), GOLD));
    }

    header = header.child(
        button("btn-sort", i18n::btn_sort(l), BtnKind::Subtle)
            .py(5.0)
            .on_press(controller::human_sort_hand),
    );

    let mut rack = row().gap(5.0).center();
    let mut drawn_el: Option<El> = None;

    for tile in &p.hand {
        let tid = tile.id;
        let selected = s.selected_tile_id == Some(tid);
        let lifted = if selected { 12.0 } else { 0.0 };
        let tile_btn = col()
            .key(format!("tile-{tid}"))
            .cursor(Cursor::Pointer)
            .pb(lifted)
            .on_press(move |s: &mut AppState| controller::human_click_tile(s, tid))
            .child(render_tile_face(
                tile.kind,
                48.0,
                66.0,
                selected,
                s.show_indices,
            ));
        if drawn_id == Some(tid) && drawn_el.is_none() {
            drawn_el = Some(tile_btn);
        } else {
            rack = rack.child(tile_btn);
        }
    }

    if let Some(de) = drawn_el {
        rack = rack.child(el().w(14.0)).child(de);
    }

    let mut melds_row = row().gap(8.0).center();
    for m in &p.melds {
        melds_row = melds_row.child(render_meld_compact(m, 34.0, 46.0, s.show_indices));
    }

    col()
        .w_full()
        .pb(14.0)
        .pt(6.0)
        .gap(8.0)
        .fill(rgba(6, 26, 19, 0.72))
        .border(1.0, PANEL_BORDER)
        .center()
        .child(header)
        .child(row().gap(18.0).center().child(rack).child(melds_row))
}
