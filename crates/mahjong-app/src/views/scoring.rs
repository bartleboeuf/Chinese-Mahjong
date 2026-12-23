use crate::app_state::{AppState, Screen};
use crate::controller;
use crate::i18n;
use crate::theme::{GOLD, PANEL_BORDER, PANEL_CARD, TEXT_LIGHT, TEXT_MUTED, rgba, ts};
use crate::tiles::render_tile_face;
use crate::views::widgets::{BtnKind, button};
use mahjong_core::{GamePhase, HandOutcome, Seat};
use rune::{El, col, row, spacer, text};

pub fn view_hand_over_overlay(s: &AppState) -> El {
    let l = s.lang;
    let content = match &s.game.phase {
        GamePhase::HandOver { outcome } => match outcome {
            HandOutcome::WallDraw => col()
                .gap(12.0)
                .center()
                .child(
                    text(i18n::score_wall_draw_title(l))
                        .font(ts(28.0, 700.0))
                        .color(GOLD),
                )
                .child(
                    text(i18n::score_wall_draw_desc(l))
                        .font(ts(13.5, 400.0))
                        .color(TEXT_LIGHT),
                )
                .child(
                    button("btn-next-hand", i18n::btn_next_hand(l), BtnKind::Primary)
                        .on_press(controller::human_next_hand),
                ),
            HandOutcome::Win { wins, deltas } => {
                let mut card = col().gap(14.0).w_full().center();
                card = card.child(
                    text(i18n::score_mahjong_title(l))
                        .font(ts(28.0, 700.0))
                        .color(GOLD),
                );

                for win in wins {
                    let how =
                        i18n::score_win_mode(l, win.score.is_all_flowers, win.score.is_self_draw);
                    card = card.child(
                        text(format!("{} — {how}", controller::seat_label(s, win.winner)))
                            .font(ts(14.5, 600.0))
                            .color(TEXT_LIGHT),
                    );

                    let mut hand_row = row().gap(3.0).center();
                    for t in &win.hand_snapshot {
                        hand_row = hand_row.child(render_tile_face(
                            t.kind,
                            30.0,
                            42.0,
                            false,
                            s.show_indices,
                        ));
                    }
                    card = card.child(hand_row);

                    let mut breakdown = col()
                        .w_full()
                        .padding(12.0)
                        .gap(5.0)
                        .radius(10.0)
                        .fill(rgba(0, 0, 0, 0.28));
                    for item in &win.score.items {
                        let pts = item.fans * item.count;
                        let count_sfx = if item.count > 1 {
                            format!(" ×{}", item.count)
                        } else {
                            String::new()
                        };
                        let name = i18n::fan_name(l, item.name_en, item.name_zh);
                        breakdown = breakdown.child(
                            row()
                                .w_full()
                                .child(
                                    text(format!("{name}{count_sfx}"))
                                        .font(ts(12.5, 500.0))
                                        .color(TEXT_LIGHT),
                                )
                                .child(spacer())
                                .child(
                                    text(format!("{pts} {}", i18n::fan_word(l)))
                                        .font(ts(12.5, 600.0))
                                        .color(GOLD),
                                ),
                        );
                    }
                    if win.score.flower_fan > 0 {
                        let flabel = i18n::flower_bonus_label(l, win.flowers_snapshot.is_empty());
                        breakdown = breakdown.child(
                            row()
                                .w_full()
                                .child(text(flabel).font(ts(12.5, 500.0)).color(TEXT_MUTED))
                                .child(spacer())
                                .child(
                                    text(format!(
                                        "+{} {}",
                                        win.score.flower_fan,
                                        i18n::fan_word(l)
                                    ))
                                    .font(ts(12.5, 600.0))
                                    .color(GOLD),
                                ),
                        );
                    }
                    breakdown = breakdown.child(
                        row()
                            .w_full()
                            .pt(6.0)
                            .child(text(i18n::total_label(l)).font(ts(13.5, 700.0)).color(GOLD))
                            .child(spacer())
                            .child(
                                text(i18n::total_value(
                                    l,
                                    win.score.total_fan,
                                    win.score.payout_per_payer,
                                ))
                                .font(ts(13.5, 700.0))
                                .color(GOLD),
                            ),
                    );
                    card = card.child(breakdown);
                }

                let mut scores_row = row().gap(10.0).center();
                for seat in Seat::ALL {
                    let d = deltas[seat.index()];
                    let sign = if d >= 0 { "+" } else { "" };
                    scores_row = scores_row.child(
                        col()
                            .px(10.0)
                            .py(6.0)
                            .radius(8.0)
                            .fill(rgba(255, 255, 255, 0.06))
                            .center()
                            .child(
                                text(controller::seat_label(s, seat))
                                    .font(ts(11.0, 500.0))
                                    .color(TEXT_MUTED),
                            )
                            .child(
                                text(format!("{} ({sign}{d})", s.game.player(seat).bankroll))
                                    .font(ts(12.5, 600.0))
                                    .color(TEXT_LIGHT),
                            ),
                    );
                }
                card = card.child(scores_row).child(
                    button("btn-next-hand", i18n::btn_next_hand(l), BtnKind::Primary)
                        .py(10.0)
                        .on_press(controller::human_next_hand),
                );
                card
            }
        },
        GamePhase::MatchOver {
            final_scores,
            winner,
        } => {
            let mut card = col()
                .gap(14.0)
                .center()
                .child(
                    text(i18n::match_complete_title(l))
                        .font(ts(28.0, 700.0))
                        .color(GOLD),
                )
                .child(
                    text(i18n::champion_label(l, &controller::seat_label(s, *winner)))
                        .font(ts(16.0, 600.0))
                        .color(TEXT_LIGHT),
                );
            for seat in Seat::ALL {
                card = card.child(
                    row()
                        .w(280.0)
                        .child(
                            text(controller::seat_label(s, seat))
                                .font(ts(13.0, 500.0))
                                .color(TEXT_LIGHT),
                        )
                        .child(spacer())
                        .child(
                            text(format!(
                                "{} {}",
                                final_scores[seat.index()],
                                i18n::pts_unit(l)
                            ))
                            .font(ts(13.0, 700.0))
                            .color(GOLD),
                        ),
                );
            }
            card.child(
                row()
                    .gap(10.0)
                    .child(
                        button("btn-rematch", i18n::btn_rematch(l), BtnKind::Primary)
                            .on_press(controller::start_new_match),
                    )
                    .child(
                        button("btn-over-menu", i18n::btn_menu(l), BtnKind::Subtle)
                            .on_press(|s: &mut AppState| s.screen = Screen::Menu),
                    ),
            )
        }
        _ => return col(),
    };

    col()
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .fill(rgba(0, 0, 0, 0.65))
        .center()
        .child(
            col()
                .w(700.0)
                .padding(24.0)
                .radius(16.0)
                .fill(PANEL_CARD)
                .border(1.5, PANEL_BORDER)
                .shadow(16.0, 40.0, rgba(0, 0, 0, 0.6))
                .center()
                .child(content),
        )
}
