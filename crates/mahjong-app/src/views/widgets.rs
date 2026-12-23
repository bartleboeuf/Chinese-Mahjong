use crate::app_state::AppState;
use crate::controller;
use crate::i18n::Lang;
use crate::theme::{
    BTN_DANGER, BTN_PRIMARY, BTN_PRIMARY_TEXT, BTN_SUBTLE, BTN_SUBTLE_BORDER, GOLD, PANEL_BORDER,
    TEXT_LIGHT, rgba, ts,
};
use rune::{Color, Cursor, El, row, text};

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum BtnKind {
    Primary,
    Subtle,
    Danger,
}

pub fn button(key: impl Into<String>, label: impl Into<String>, kind: BtnKind) -> El {
    let (bg, fg, border) = match kind {
        BtnKind::Primary => (BTN_PRIMARY, BTN_PRIMARY_TEXT, BTN_PRIMARY),
        BtnKind::Subtle => (BTN_SUBTLE, TEXT_LIGHT, BTN_SUBTLE_BORDER),
        BtnKind::Danger => (BTN_DANGER, TEXT_LIGHT, BTN_DANGER),
    };
    row()
        .key(key.into())
        .role("button")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(14.0)
        .py(8.0)
        .radius(8.0)
        .fill(bg)
        .border(1.0, border)
        .center()
        .child(text(label.into()).font(ts(13.0, 600.0)).color(fg))
}

pub fn badge(label: impl Into<String>, bg: Color, fg: Color) -> El {
    row()
        .px(8.0)
        .py(3.0)
        .radius(6.0)
        .fill(bg)
        .center()
        .child(text(label.into()).font(ts(11.0, 600.0)).color(fg))
}

/// Compact `EN | FR | 中文` segmented switcher shown in the upper-right corner.
pub fn lang_switcher(current: Lang) -> El {
    let mut r = row()
        .key("lang-switcher")
        .gap(2.0)
        .padding(2.0)
        .radius(8.0)
        .fill(rgba(0, 0, 0, 0.28))
        .border(1.0, PANEL_BORDER)
        .center();
    for lang in Lang::ALL {
        let active = lang == current;
        let bg = if active { GOLD } else { Color::TRANSPARENT };
        let fg = if active { BTN_PRIMARY_TEXT } else { TEXT_LIGHT };
        r = r.child(
            row()
                .key(format!("lang-{}", lang.code()))
                .role("button")
                .focusable(true)
                .cursor(Cursor::Pointer)
                .px(8.0)
                .py(4.0)
                .radius(6.0)
                .fill(bg)
                .center()
                .on_press(move |s: &mut AppState| controller::set_lang(s, lang))
                .child(text(lang.code()).font(ts(11.5, 700.0)).color(fg)),
        );
    }
    r
}
