use crate::app_state::AppState;
use crate::controller;
use crate::i18n;
use crate::logo;
use crate::theme::{FELT_BG, GOLD, PANEL_BORDER, PANEL_CARD, TEXT_LIGHT, TEXT_MUTED, rgba, ts};
use crate::tiles::render_tile_face;
use crate::views::widgets::{BtnKind, button, lang_switcher};
use mahjong_core::{Dragon, Suit, TileKind, Wind};
use rune::{El, Tx, col, el, row, text};

pub fn view_menu(s: &AppState) -> El {
    let l = s.lang;
    let showcase = row()
        .gap(8.0)
        .center()
        .child(render_tile_face(
            TileKind::Wind(Wind::East),
            44.0,
            60.0,
            false,
            false,
        ))
        .child(render_tile_face(
            TileKind::Dragon(Dragon::Red),
            44.0,
            60.0,
            false,
            false,
        ))
        .child(render_tile_face(
            TileKind::Suit {
                suit: Suit::Circles,
                rank: 1,
            },
            44.0,
            60.0,
            false,
            false,
        ))
        .child(render_tile_face(
            TileKind::Suit {
                suit: Suit::Bamboos,
                rank: 1,
            },
            44.0,
            60.0,
            false,
            false,
        ))
        .child(render_tile_face(
            TileKind::Suit {
                suit: Suit::Characters,
                rank: 9,
            },
            44.0,
            60.0,
            false,
            false,
        ))
        .child(render_tile_face(
            TileKind::Dragon(Dragon::Green),
            44.0,
            60.0,
            false,
            false,
        ));

    let options_grid = col()
        .gap(8.0)
        .w_full()
        .child(
            row()
                .gap(8.0)
                .w_full()
                .child(
                    button(
                        "opt-flowers",
                        i18n::opt_flowers(l, s.game.config.include_flowers),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_flowers),
                )
                .child(
                    button(
                        "opt-minfan",
                        i18n::opt_min_fan(l, s.game.config.min_fan),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_min_fan),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .w_full()
                .child(
                    button("opt-ai", i18n::opt_ai(l, s.difficulty), BtnKind::Subtle)
                        .grow(1.0)
                        .on_press(controller::toggle_difficulty),
                )
                .child(
                    button(
                        "opt-setup",
                        i18n::opt_setup(l, s.quick_start),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_quick_start),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .w_full()
                .child(
                    button(
                        "opt-hints",
                        i18n::opt_hints(l, s.show_hints),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_hints),
                )
                .child(
                    button(
                        "opt-indices",
                        i18n::opt_indices(l, s.show_indices),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_indices),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .w_full()
                .child(
                    button(
                        "opt-guoshui",
                        i18n::opt_guo_shui(l, s.game.config.enable_guo_shui),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_guo_shui),
                )
                .child(
                    button(
                        "opt-robkong",
                        i18n::opt_robbing_kong(l, s.game.config.enable_robbing_kong),
                        BtnKind::Subtle,
                    )
                    .grow(1.0)
                    .on_press(controller::toggle_robbing_kong),
                ),
        )
        .child(
            row().gap(8.0).w_full().child(
                button(
                    "opt-music",
                    i18n::opt_music(l, s.music_enabled),
                    BtnKind::Subtle,
                )
                .grow(1.0)
                .on_press(controller::toggle_music),
            ),
        );

    let card = col()
        .w(560.0)
        .padding(32.0)
        .gap(20.0)
        .radius(18.0)
        .fill(PANEL_CARD)
        .border(1.5, PANEL_BORDER)
        .shadow(16.0, 40.0, rgba(0, 0, 0, 0.5))
        .center()
        .child(
            col()
                .center()
                .gap(6.0)
                .child(text("中国麻将").font(ts(42.0, 700.0)).color(GOLD))
                .child(
                    text(i18n::app_title(l))
                        .font(ts(18.0, 600.0))
                        .color(TEXT_LIGHT),
                )
                .child(
                    text(i18n::app_subtitle(l))
                        .font(ts(12.5, 400.0))
                        .color(TEXT_MUTED),
                ),
        )
        .child(el().size(92.0, 92.0).pixels(logo::pixels()))
        .child(showcase)
        .child(options_grid)
        .child(
            row()
                .gap(12.0)
                .w_full()
                .child(
                    button("btn-play", i18n::btn_start_match(l), BtnKind::Primary)
                        .grow(1.5)
                        .py(12.0)
                        .on_press(controller::start_new_match),
                )
                .child(
                    button("btn-guide", i18n::btn_rules(l), BtnKind::Subtle)
                        .grow(1.0)
                        .py(12.0)
                        .on_press(|s: &mut AppState| s.show_guide = true),
                ),
        );
    let card = card.child(
        row()
            .gap(12.0)
            .w_full()
            .child(
                button("btn-about", i18n::btn_about(l), BtnKind::Subtle)
                    .grow(1.0)
                    .on_press(|s: &mut AppState| s.show_about = true),
            )
            .child(
                button("btn-exit-game", i18n::btn_exit_game(l), BtnKind::Danger)
                    .grow(1.0)
                    .on_press(|_: &mut AppState, tx: &mut Tx| tx.request_quit()),
            ),
    );

    col()
        .w_full()
        .h_full()
        .fill(FELT_BG)
        .center()
        .child(
            row()
                .w_full()
                .px(16.0)
                .py(12.0)
                .absolute(0.0, 0.0)
                .justify_end()
                .child(lang_switcher(l)),
        )
        .child(card)
}
