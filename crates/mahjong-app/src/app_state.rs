use crate::i18n::{self, Lang};
use mahjong_ai::Difficulty;
use mahjong_core::{GameConfig, GameState, new_match, start_hand_immediately};
use std::sync::atomic::Ordering;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Screen {
    Menu,
    Playing,
}

pub struct AppState {
    pub screen: Screen,
    pub lang: Lang,
    pub game: GameState,
    pub difficulty: Difficulty,
    pub selected_tile_id: Option<u8>,
    pub show_guide: bool,
    pub show_about: bool,
    pub show_hints: bool,
    pub show_indices: bool,
    pub quick_start: bool,
    pub music_enabled: bool,
    pub status_msg: String,
    pub now_sec: f64,
    pub next_ai_action_sec: f64,
    pub match_counter: u64,
}

impl Default for AppState {
    fn default() -> Self {
        let config = GameConfig::default();
        let game = new_match(config, 2026_1220);
        let lang = Lang::En;
        Self {
            screen: Screen::Menu,
            lang,
            game,
            difficulty: Difficulty::Standard,
            selected_tile_id: None,
            show_guide: false,
            show_about: false,
            show_hints: true,
            show_indices: true,
            quick_start: true,
            music_enabled: crate::music::ENABLED.load(Ordering::Relaxed),
            status_msg: i18n::msg_configure(lang).into(),
            now_sec: 0.0,
            next_ai_action_sec: 0.0,
            match_counter: 1,
        }
    }
}

impl AppState {
    pub fn seed_for_next_match(&mut self) -> u64 {
        self.match_counter += 1;
        2026_1220u64.wrapping_add(self.match_counter.wrapping_mul(0x9E37_79B9))
    }

    pub fn human_seat(&self) -> mahjong_core::Seat {
        mahjong_core::Seat(0)
    }

    pub fn demo_table(&mut self) {
        let mut cfg = self.game.config.clone();
        cfg.skip_seating_and_dealer_roll = true;
        self.game = new_match(cfg, 4242);
        start_hand_immediately(&mut self.game);
        self.screen = Screen::Playing;
        self.status_msg = i18n::msg_east_first(self.lang).into();
    }
}
