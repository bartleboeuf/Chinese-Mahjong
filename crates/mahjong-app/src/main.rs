#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app_state;
mod controller;
mod i18n;
mod logo;
mod music;
mod theme;
mod tiles;
mod views;

use app_state::AppState;
use i18n::Lang;
use rune::{AppSpec, Tx};

fn poll(s: &mut AppState, now: f64, _tx: &mut Tx) -> bool {
    controller::tick_ai(s, now)
}

fn main() {
    #[cfg(target_os = "windows")]
    rune::set_app_icon_resource(1);

    let _music = music::start();

    rune::run(AppSpec::<AppState> {
        scenes: &[
            ("table", |s| s.demo_table()),
            ("guide", |s| {
                s.demo_table();
                s.show_guide = true;
            }),
            ("about", |s| s.show_about = true),
            ("menu-fr", |s| controller::set_lang(s, Lang::Fr)),
            ("menu-zh", |s| controller::set_lang(s, Lang::Zh)),
            ("table-fr", |s| {
                s.demo_table();
                controller::set_lang(s, Lang::Fr);
            }),
            ("table-zh", |s| {
                s.demo_table();
                controller::set_lang(s, Lang::Zh);
            }),
            ("guide-fr", |s| {
                s.demo_table();
                controller::set_lang(s, Lang::Fr);
                s.show_guide = true;
            }),
            ("guide-zh", |s| {
                s.demo_table();
                controller::set_lang(s, Lang::Zh);
                s.show_guide = true;
            }),
        ],
        poll: Some(poll),
        ..AppSpec::new(
            "Chinese Mahjong",
            (1280.0, 780.0),
            AppState::default,
            views::root_view,
        )
    });
}
