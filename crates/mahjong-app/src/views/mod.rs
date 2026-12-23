pub mod about;
pub mod guide;
pub mod menu;
pub mod scoring;
pub mod table;
pub mod widgets;

use crate::app_state::{AppState, Screen};
use crate::theme::FELT_BG;
use rune::{Cx, El, col};

pub fn root_view(s: &AppState, _: &mut Cx<AppState>) -> El {
    let base = match s.screen {
        Screen::Menu => menu::view_menu(s),
        Screen::Playing => table::view_table(s),
    };

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(FELT_BG)
        .child(base);

    if s.show_guide {
        root = root.child(guide::view_guide_overlay(s));
    }
    if s.show_about {
        root = root.child(about::view_about_overlay(s));
    }

    root
}
