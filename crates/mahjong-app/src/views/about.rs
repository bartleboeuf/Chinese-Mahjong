use crate::app_state::AppState;
use crate::i18n;
use crate::logo;
use crate::theme::{GOLD, PANEL_BORDER, PANEL_CARD, TEXT_LIGHT, TEXT_MUTED, rgba, ts};
use crate::views::widgets::{BtnKind, button};
use rune::{El, col, el, text};

pub fn view_about_overlay(s: &AppState) -> El {
    let l = s.lang;
    let card = col()
        .w(440.0)
        .padding(24.0)
        .gap(12.0)
        .radius(16.0)
        .fill(PANEL_CARD)
        .border(1.5, PANEL_BORDER)
        .shadow(16.0, 40.0, rgba(0, 0, 0, 0.6))
        .center()
        .child(el().size(112.0, 112.0).pixels(logo::pixels()))
        .child(text(i18n::about_title(l)).font(ts(20.0, 700.0)).color(GOLD))
        .child(
            text(i18n::about_version(l, env!("CARGO_PKG_VERSION")))
                .font(ts(13.0, 500.0))
                .color(TEXT_LIGHT),
        )
        .child(
            text(i18n::about_author(l, env!("CARGO_PKG_AUTHORS")))
                .font(ts(12.0, 400.0))
                .color(TEXT_MUTED),
        )
        .child(
            text(i18n::about_license(l))
                .font(ts(12.0, 400.0))
                .color(TEXT_MUTED),
        )
        .child(
            button("btn-close-about", i18n::btn_close(l), BtnKind::Primary)
                .on_press(|s: &mut AppState| s.show_about = false),
        );

    col()
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .fill(rgba(0, 0, 0, 0.72))
        .center()
        .child(card)
}
