use crate::app_state::AppState;
use crate::i18n;
use crate::theme::{GOLD, PANEL_BORDER, PANEL_CARD, TEXT_LIGHT, rgba, ts};
use crate::views::widgets::{BtnKind, button, lang_switcher};
use rune::{El, ScrollSpec, col, row, spacer, text};

pub fn view_guide_overlay(s: &AppState) -> El {
    let l = s.lang;

    let mut manual = col().w_full().gap(10.0);
    for &(heading, paragraphs) in i18n::guide_sections(l) {
        let mut section = col()
            .w_full()
            .gap(5.0)
            .padding(10.0)
            .radius(8.0)
            .fill(rgba(0, 0, 0, 0.18))
            .child(text(heading).font(ts(14.0, 700.0)).color(GOLD));
        for &paragraph in paragraphs {
            section = section.child(
                text(paragraph)
                    .wrap()
                    .w_full()
                    .font(ts(12.0, 400.0))
                    .color(TEXT_LIGHT),
            );
        }
        manual = manual.child(section);
    }

    let mut table = col()
        .w_full()
        .gap(5.0)
        .padding(12.0)
        .radius(10.0)
        .fill(rgba(0, 0, 0, 0.28));
    for &(tier, desc) in i18n::guide_patterns(l) {
        table = table.child(
            row()
                .w_full()
                .gap(12.0)
                .child(text(tier).w(62.0).font(ts(11.5, 700.0)).color(GOLD))
                .child(
                    text(desc)
                        .wrap()
                        .grow(1.0)
                        .font(ts(11.5, 400.0))
                        .color(TEXT_LIGHT),
                ),
        );
    }

    let scoring = col()
        .w_full()
        .gap(8.0)
        .child(
            text(i18n::guide_scoring_title(l))
                .font(ts(16.0, 700.0))
                .color(GOLD),
        )
        .child(table);
    let content = col()
        .w_full()
        .gap(14.0)
        .padding(8.0)
        .child(manual)
        .child(scoring);

    let card = col()
        .w(1120.0)
        .h(720.0)
        .padding(20.0)
        .gap(12.0)
        .radius(16.0)
        .fill(PANEL_CARD)
        .border(1.5, PANEL_BORDER)
        .shadow(16.0, 40.0, rgba(0, 0, 0, 0.6))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center()
                .child(text(i18n::guide_title(l)).font(ts(20.0, 700.0)).color(GOLD))
                .child(spacer())
                .child(lang_switcher(l))
                .child(
                    button("btn-close-guide", i18n::btn_close(l), BtnKind::Primary)
                        .on_press(|s: &mut AppState| s.show_guide = false),
                ),
        )
        .child(
            col()
                .key("guide-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(content),
        );

    col()
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .fill(rgba(0, 0, 0, 0.72))
        .center()
        .child(card)
}
