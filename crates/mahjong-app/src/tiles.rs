use crate::theme::{
    GOLD, INK_BLUE, INK_DARK, INK_FLOWER, INK_GREEN, INK_RED, INK_SEASON, TILE_BACK,
    TILE_BACK_INNER, TILE_FACE, TILE_FACE_SELECTED, TILE_RIM, TILE_SHADOW,
};
use mahjong_core::{Dragon, Suit, TileKind, Wind};
use rune::{Color, El, LineCap, Shape, canvas, col, el, text};

fn circle_poly(cx: f32, cy: f32, r: f32, segs: usize) -> Vec<[f32; 2]> {
    (0..segs)
        .map(|i| {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            [cx + a.cos() * r, cy + a.sin() * r]
        })
        .collect()
}

fn draw_dot(shape: Shape, cx: f32, cy: f32, r: f32, color: Color) -> Shape {
    let outer = circle_poly(cx, cy, r, 16);
    let inner = circle_poly(cx, cy, r * 0.45, 12);
    shape.fill(outer, color).fill(inner, TILE_FACE)
}

fn dots_shape(rank: u8, w: f32, h: f32) -> Shape {
    let mut s = Shape::new().view_box(w, h);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let dx = w * 0.25;
    let dy = h * 0.28;
    let r = (w.min(h) * 0.135).max(2.2);

    match rank {
        1 => {
            s = s
                .fill(circle_poly(cx, cy, r * 2.1, 20), INK_GREEN)
                .fill(circle_poly(cx, cy, r * 1.45, 18), TILE_FACE)
                .fill(circle_poly(cx, cy, r * 1.1, 16), INK_RED)
                .fill(circle_poly(cx, cy, r * 0.45, 12), GOLD);
        }
        2 => {
            s = draw_dot(s, cx, cy - h * 0.2, r * 1.15, INK_GREEN);
            s = draw_dot(s, cx, cy + h * 0.2, r * 1.15, INK_BLUE);
        }
        3 => {
            s = draw_dot(s, cx - dx, cy - dy, r * 1.05, INK_BLUE);
            s = draw_dot(s, cx, cy, r * 1.05, INK_RED);
            s = draw_dot(s, cx + dx, cy + dy, r * 1.05, INK_GREEN);
        }
        4 => {
            for (x, y, c) in [
                (cx - dx, cy - dy * 0.78, INK_BLUE),
                (cx + dx, cy - dy * 0.78, INK_GREEN),
                (cx - dx, cy + dy * 0.78, INK_GREEN),
                (cx + dx, cy + dy * 0.78, INK_BLUE),
            ] {
                s = draw_dot(s, x, y, r * 1.05, c);
            }
        }
        5 => {
            for (x, y, c) in [
                (cx - dx, cy - dy * 0.85, INK_BLUE),
                (cx + dx, cy - dy * 0.85, INK_GREEN),
                (cx, cy, INK_RED),
                (cx - dx, cy + dy * 0.85, INK_GREEN),
                (cx + dx, cy + dy * 0.85, INK_BLUE),
            ] {
                s = draw_dot(s, x, y, r * 0.98, c);
            }
        }
        6 => {
            for (x, y, c) in [
                (cx - dx, cy - dy * 0.95, INK_GREEN),
                (cx + dx, cy - dy * 0.95, INK_GREEN),
                (cx - dx, cy, INK_RED),
                (cx + dx, cy, INK_RED),
                (cx - dx, cy + dy * 0.95, INK_RED),
                (cx + dx, cy + dy * 0.95, INK_RED),
            ] {
                s = draw_dot(s, x, y, r * 0.92, c);
            }
        }
        7 => {
            for (x, y, c) in [
                (cx - dx * 0.95, cy - dy * 1.05, INK_GREEN),
                (cx, cy - dy * 0.75, INK_GREEN),
                (cx + dx * 0.95, cy - dy * 0.45, INK_GREEN),
                (cx - dx * 0.85, cy + dy * 0.25, INK_RED),
                (cx + dx * 0.85, cy + dy * 0.25, INK_RED),
                (cx - dx * 0.85, cy + dy * 1.02, INK_RED),
                (cx + dx * 0.85, cy + dy * 1.02, INK_RED),
            ] {
                s = draw_dot(s, x, y, r * 0.80, c);
            }
        }
        8 => {
            for row_i in 0..4 {
                let y = h * (0.19 + row_i as f32 * 0.205);
                s = draw_dot(s, cx - dx * 0.85, y, r * 0.76, INK_BLUE);
                s = draw_dot(s, cx + dx * 0.85, y, r * 0.76, INK_BLUE);
            }
        }
        _ => {
            for row_i in 0..3 {
                let y = h * (0.23 + row_i as f32 * 0.27);
                let col_c = match row_i {
                    0 => INK_BLUE,
                    1 => INK_RED,
                    _ => INK_GREEN,
                };
                for col_i in [-1.0f32, 0.0, 1.0] {
                    s = draw_dot(s, cx + col_i * dx * 1.02, y, r * 0.72, col_c);
                }
            }
        }
    }
    s
}

fn draw_stalk(shape: Shape, cx: f32, cy: f32, len: f32, thick: f32, color: Color) -> Shape {
    shape
        .line(
            [cx, cy - len * 0.5],
            [cx, cy + len * 0.5],
            thick,
            LineCap::Round,
            color,
        )
        .line(
            [cx - thick * 0.45, cy],
            [cx + thick * 0.45, cy],
            1.1,
            LineCap::Butt,
            TILE_FACE,
        )
}

fn bams_shape(rank: u8, w: f32, h: f32) -> Shape {
    let mut s = Shape::new().view_box(w, h);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let dx = w * 0.26;
    let thick = (w * 0.13).max(2.6);
    let sl = h * 0.21;

    match rank {
        1 => {
            // Stylized emerald bird/peacock emblem
            s = s
                .fill(circle_poly(cx, cy + h * 0.06, w * 0.25, 16), INK_GREEN)
                .fill(
                    circle_poly(cx - w * 0.03, cy - h * 0.16, w * 0.12, 12),
                    INK_RED,
                )
                .line(
                    [cx - w * 0.08, cy + h * 0.12],
                    [cx + w * 0.18, cy + h * 0.28],
                    thick * 0.8,
                    LineCap::Round,
                    INK_BLUE,
                )
                .line(
                    [cx + w * 0.04, cy - h * 0.16],
                    [cx + w * 0.20, cy - h * 0.14],
                    thick * 0.45,
                    LineCap::Round,
                    GOLD,
                )
                .fill(circle_poly(cx, cy + h * 0.06, w * 0.08, 10), GOLD);
        }
        2 => {
            s = draw_stalk(s, cx, cy - h * 0.2, sl * 1.15, thick, INK_BLUE);
            s = draw_stalk(s, cx, cy + h * 0.2, sl * 1.15, thick, INK_GREEN);
        }
        3 => {
            s = draw_stalk(s, cx, cy - h * 0.2, sl * 1.05, thick, INK_GREEN);
            s = draw_stalk(s, cx - dx, cy + h * 0.2, sl * 1.05, thick, INK_GREEN);
            s = draw_stalk(s, cx + dx, cy + h * 0.2, sl * 1.05, thick, INK_GREEN);
        }
        4 => {
            for (x, y, c) in [
                (cx - dx, cy - h * 0.2, INK_BLUE),
                (cx + dx, cy - h * 0.2, INK_GREEN),
                (cx - dx, cy + h * 0.2, INK_GREEN),
                (cx + dx, cy + h * 0.2, INK_BLUE),
            ] {
                s = draw_stalk(s, x, y, sl * 1.05, thick, c);
            }
        }
        5 => {
            for (x, y, c) in [
                (cx - dx, cy - h * 0.2, INK_GREEN),
                (cx + dx, cy - h * 0.2, INK_BLUE),
                (cx, cy, INK_RED),
                (cx - dx, cy + h * 0.2, INK_BLUE),
                (cx + dx, cy + h * 0.2, INK_GREEN),
            ] {
                s = draw_stalk(s, x, y, sl * 0.98, thick * 0.92, c);
            }
        }
        6 => {
            for x in [cx - dx, cx, cx + dx] {
                s = draw_stalk(s, x, cy - h * 0.2, sl * 1.0, thick * 0.88, INK_GREEN);
                s = draw_stalk(s, x, cy + h * 0.2, sl * 1.0, thick * 0.88, INK_GREEN);
            }
        }
        7 => {
            s = draw_stalk(s, cx, cy - h * 0.28, sl * 0.78, thick * 0.82, INK_RED);
            for x in [cx - dx, cx, cx + dx] {
                s = draw_stalk(s, x, cy + h * 0.02, sl * 0.78, thick * 0.82, INK_GREEN);
                s = draw_stalk(s, x, cy + h * 0.30, sl * 0.78, thick * 0.82, INK_BLUE);
            }
        }
        8 => {
            for x in [
                cx - dx * 1.12,
                cx - dx * 0.38,
                cx + dx * 0.38,
                cx + dx * 1.12,
            ] {
                s = draw_stalk(s, x, cy - h * 0.2, sl * 0.95, thick * 0.74, INK_GREEN);
                s = draw_stalk(s, x, cy + h * 0.2, sl * 0.95, thick * 0.74, INK_GREEN);
            }
        }
        _ => {
            for row_i in 0..3 {
                let y = h * (0.21 + row_i as f32 * 0.29);
                for (ci, x) in [cx - dx * 1.05, cx, cx + dx * 1.05].into_iter().enumerate() {
                    let c = if ci == 1 {
                        INK_RED
                    } else if ci == 0 {
                        INK_GREEN
                    } else {
                        INK_BLUE
                    };
                    s = draw_stalk(s, x, y, sl * 0.74, thick * 0.80, c);
                }
            }
        }
    }
    s
}

fn white_dragon_shape(w: f32, h: f32) -> Shape {
    let px = w * 0.16;
    let py = h * 0.16;
    let x1 = px;
    let y1 = py;
    let x2 = w - px;
    let y2 = h - py;
    Shape::new()
        .view_box(w, h)
        .stroke(
            vec![[x1, y1], [x2, y1], [x2, y2], [x1, y2], [x1, y1]],
            (w * 0.08).max(1.8),
            INK_BLUE,
        )
        .stroke(
            vec![
                [x1 + 3.0, y1 + 3.0],
                [x2 - 3.0, y1 + 3.0],
                [x2 - 3.0, y2 - 3.0],
                [x1 + 3.0, y2 - 3.0],
                [x1 + 3.0, y1 + 3.0],
            ],
            1.0,
            INK_DARK,
        )
}

/// Renders a crisp face-up Mahjong tile of logical size `(w, h)`.
pub fn render_tile_face(kind: TileKind, w: f32, h: f32, selected: bool, show_index: bool) -> El {
    let face = if selected {
        TILE_FACE_SELECTED
    } else {
        TILE_FACE
    };
    let border_c = if selected { GOLD } else { TILE_RIM };
    let border_w = if selected { 2.2 } else { 1.2 };
    let radius = (w * 0.14).clamp(3.0, 8.0);
    let has_idx = show_index && w >= 28.0;
    let inner_w = (w - 8.0).max(8.0);
    let inner_h = (h - if has_idx { 14.0 } else { 8.0 }).max(10.0);

    let body: El = match kind {
        TileKind::Suit {
            suit: Suit::Circles,
            rank,
        } => canvas(dots_shape(rank, inner_w, inner_h)).size(inner_w, inner_h),
        TileKind::Suit {
            suit: Suit::Bamboos,
            rank,
        } => canvas(bams_shape(rank, inner_w, inner_h)).size(inner_w, inner_h),
        TileKind::Suit {
            suit: Suit::Characters,
            rank: _,
        } => col()
            .center()
            .gap(0.0)
            .child(
                text(kind.zh_char())
                    .font(crate::theme::ts(
                        (h * if has_idx { 0.28 } else { 0.34 }).max(9.0),
                        700.0,
                    ))
                    .color(INK_DARK),
            )
            .child(
                text("万")
                    .font(crate::theme::ts(
                        (h * if has_idx { 0.26 } else { 0.31 }).max(8.5),
                        700.0,
                    ))
                    .color(INK_RED),
            ),
        TileKind::Wind(wind) => {
            let color = if wind == Wind::East {
                INK_RED
            } else {
                INK_DARK
            };
            col().center().child(
                text(wind.zh())
                    .font(crate::theme::ts((h * 0.42).max(11.0), 700.0))
                    .color(color),
            )
        }
        TileKind::Dragon(Dragon::White) => {
            canvas(white_dragon_shape(inner_w, inner_h)).size(inner_w, inner_h)
        }
        TileKind::Dragon(d) => {
            let color = match d {
                Dragon::Red => INK_RED,
                Dragon::Green => INK_GREEN,
                Dragon::White => INK_BLUE,
            };
            col().center().child(
                text(d.zh())
                    .font(crate::theme::ts((h * 0.42).max(11.0), 700.0))
                    .color(color),
            )
        }
        TileKind::Flower(_) => col()
            .center()
            .gap(0.0)
            .child(
                text(kind.zh_char())
                    .font(crate::theme::ts((h * 0.30).max(8.0), 700.0))
                    .color(INK_FLOWER),
            )
            .child(
                text("花")
                    .font(crate::theme::ts((h * 0.17).max(6.5), 600.0))
                    .color(INK_FLOWER),
            ),
        TileKind::Season(_) => col()
            .center()
            .gap(0.0)
            .child(
                text(kind.zh_char())
                    .font(crate::theme::ts((h * 0.30).max(8.0), 700.0))
                    .color(INK_SEASON),
            )
            .child(
                text("季")
                    .font(crate::theme::ts((h * 0.17).max(6.5), 600.0))
                    .color(INK_SEASON),
            ),
    };

    let mut tile = el()
        .size(w, h)
        .radius(radius)
        .fill(face)
        .border(border_w, border_c)
        .shadow(
            if selected { 6.0 } else { 2.0 },
            if selected { 10.0 } else { 4.0 },
            TILE_SHADOW,
        )
        .center()
        .child(if has_idx {
            col().pt(7.0).center().child(body)
        } else {
            body
        });

    if has_idx {
        let code = kind.short_code();
        let idx_color = match kind {
            TileKind::Suit {
                suit: Suit::Circles,
                ..
            } => INK_BLUE,
            TileKind::Suit {
                suit: Suit::Bamboos,
                ..
            } => INK_GREEN,
            TileKind::Suit {
                suit: Suit::Characters,
                ..
            } => INK_RED,
            TileKind::Flower(_) => INK_FLOWER,
            TileKind::Season(_) => INK_SEASON,
            _ => INK_DARK,
        };
        tile = tile.child(
            text(code)
                .font(crate::theme::ts((w * 0.18).clamp(7.0, 9.0), 700.0))
                .color(idx_color)
                .absolute(3.5, 1.5),
        );
    }

    tile
}

/// Renders a face-down Mahjong tile back.
pub fn render_tile_back(w: f32, h: f32) -> El {
    let radius = (w * 0.14).clamp(2.5, 6.0);
    let inner_w = (w - 6.0).max(4.0);
    let inner_h = (h - 6.0).max(4.0);
    el().size(w, h)
        .radius(radius)
        .fill(TILE_BACK)
        .border(1.0, TILE_RIM)
        .shadow(1.5, 3.0, TILE_SHADOW)
        .center()
        .child(
            el().size(inner_w, inner_h)
                .radius((radius - 1.5).max(1.0))
                .fill(TILE_BACK_INNER),
        )
}
