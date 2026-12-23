use rune::Color;
use rune::tok::TextStyle;

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

pub const FELT_BG: Color = rgb(7, 36, 26);
pub const FELT_INNER: Color = rgb(11, 46, 33);
pub const FELT_BORDER: Color = rgb(28, 76, 56);
pub const PANEL_BG: Color = rgba(4, 18, 13, 0.90);
pub const PANEL_CARD: Color = rgb(9, 28, 21);
pub const PANEL_BORDER: Color = rgba(212, 175, 55, 0.42);

pub const GOLD: Color = rgb(232, 194, 92);
pub const GOLD_DIM: Color = rgb(168, 138, 66);
pub const TEXT_LIGHT: Color = rgb(240, 242, 236);
pub const TEXT_MUTED: Color = rgb(168, 190, 178);

pub const TILE_FACE: Color = rgb(250, 246, 234);
pub const TILE_FACE_SELECTED: Color = rgb(255, 248, 212);
pub const TILE_RIM: Color = rgb(196, 184, 152);
pub const TILE_BACK: Color = rgb(26, 112, 78);
pub const TILE_BACK_INNER: Color = rgb(42, 138, 98);
pub const TILE_SHADOW: Color = rgba(0, 0, 0, 0.42);

pub const INK_DARK: Color = rgb(28, 34, 38);
pub const INK_RED: Color = rgb(186, 36, 38);
pub const INK_GREEN: Color = rgb(22, 122, 62);
pub const INK_BLUE: Color = rgb(28, 76, 156);
pub const INK_FLOWER: Color = rgb(176, 72, 108);
pub const INK_SEASON: Color = rgb(36, 118, 138);

pub const BTN_PRIMARY: Color = rgb(198, 152, 48);
pub const BTN_PRIMARY_TEXT: Color = rgb(20, 24, 22);
pub const BTN_DANGER: Color = rgb(178, 48, 44);
pub const BTN_SUBTLE: Color = rgba(255, 255, 255, 0.10);
pub const BTN_SUBTLE_BORDER: Color = rgba(255, 255, 255, 0.22);

pub const fn ts(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}
