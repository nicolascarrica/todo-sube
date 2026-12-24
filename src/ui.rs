//! The interface: text, panels, dialogs and the status bar.
//! Coordinates are game pixels (240x160). Text is rasterized at twice the size it
//! occupies, which the canvas resolution shows without blur.

use macroquad::prelude::*;

use crate::input::{Button, Pad};

use crate::render::{GAME_HEIGHT, GAME_WIDTH};
use crate::text;

/// How many canvas pixels there are per game pixel.
pub const CANVAS_SCALE: f32 = 2.0;

/// Font size in canvas pixels. At this size the default font stays sharp.
const FONT_SIZE: u16 = 16;

pub const INK: Color = Color::new(0.13, 0.14, 0.21, 1.0);
pub const PAPER: Color = Color::new(0.97, 0.96, 0.91, 1.0);
const FRAME: Color = Color::new(0.45, 0.47, 0.66, 1.0);
const PANEL: Color = Color::new(0.13, 0.14, 0.21, 0.88);
const ACCENT: Color = Color::new(1.0, 0.80, 0.30, 1.0);
const EMPTY: Color = Color::new(0.36, 0.38, 0.50, 1.0);

/// Prepares every letter the game can show, before the first frame. macroquad
/// otherwise adds letters as they first appear, and when its letter texture has
/// to grow in the middle of the game, text turns into black squares.
pub fn preload_letters() {
    let letters: Vec<char> = (' '..='~').chain("áéíóúÁÉÍÓÚñÑüÜ¿¡".chars()).collect();
    let mut font = get_default_font();
    font.set_filter(FilterMode::Nearest);
    font.populate_font_cache(&letters, FONT_SIZE);
}

/// Writes a line of text. `baseline` is where the letters sit.
pub fn write(message: &str, x: f32, baseline: f32, color: Color) {
    draw_text_ex(
        message,
        x,
        baseline,
        TextParams {
            font_size: FONT_SIZE,
            font_scale: 1.0 / CANVAS_SCALE,
            color,
            ..Default::default()
        },
    );
}

/// How wide a line of text is, in game pixels.
pub fn text_width(message: &str) -> f32 {
    measure_text(message, None, FONT_SIZE, 1.0 / CANVAS_SCALE).width
}

/// The on-screen buttons, drawn over the window itself and not on the canvas.
/// Their letters are the keys that the game texts already mention.
pub fn draw_touch_buttons(buttons: &[(Button, Rect)], pad: &Pad) {
    for &(button, area) in buttons {
        let alpha = if pad.is_down(button) { 0.65 } else { 0.35 };
        let color = Color::new(PAPER.r, PAPER.g, PAPER.b, alpha);
        let center = area.center();
        let half = area.w / 2.0;
        draw_circle(center.x, center.y, half * 0.95, color);

        let label = match button {
            Button::A => "Z",
            Button::Phone => "P",
            Button::Mate => "M",
            Button::Up | Button::Down | Button::Left | Button::Right => {
                let toward = match button {
                    Button::Up => vec2(0.0, -1.0),
                    Button::Down => vec2(0.0, 1.0),
                    Button::Left => vec2(-1.0, 0.0),
                    _ => vec2(1.0, 0.0),
                };
                let side = toward.perp() * half * 0.45;
                let base = center - toward * half * 0.25;
                let tip = center + toward * half * 0.5;
                draw_triangle(tip, base + side, base - side, INK);
                continue;
            }
        };
        // Whole multiples of the preloaded size stay sharp and need no new letters.
        let scale = (area.h * 0.8 / f32::from(FONT_SIZE)).round().max(1.0);
        let size = measure_text(label, None, FONT_SIZE, scale);
        draw_text_ex(
            label,
            center.x - size.width / 2.0,
            center.y + size.offset_y / 2.0,
            TextParams {
                font_size: FONT_SIZE,
                font_scale: scale,
                color: INK,
                ..Default::default()
            },
        );
    }
}

/// A rectangle with its corner pixels cut off.
fn rounded(x: f32, y: f32, width: f32, height: f32, color: Color) {
    draw_rectangle(x + 1.0, y, width - 2.0, 1.0, color);
    draw_rectangle(x, y + 1.0, width, height - 2.0, color);
    draw_rectangle(x + 1.0, y + height - 1.0, width - 2.0, 1.0, color);
}

/// A framed sheet of paper, for dialogs and menus.
pub fn frame(x: f32, y: f32, width: f32, height: f32) {
    rounded(x, y, width, height, INK);
    rounded(x + 1.0, y + 1.0, width - 2.0, height - 2.0, FRAME);
    rounded(x + 3.0, y + 3.0, width - 6.0, height - 6.0, PAPER);
}

/// A small dark label, for signs and status panels.
pub fn tag(label: &str, x: f32, y: f32) {
    rounded(x, y, text_width(label) + 6.0, 10.0, PANEL);
    write(label, x + 3.0, y + 7.5, PAPER);
}

/// The day and energy on the left corner, the money on the right one.
pub fn draw_status(day: u32, pesos: u64, dollars: u64, energy: u32, max_energy: u32) {
    let day = text::day(day);
    let day_width = text_width(&day);
    let pips = max_energy as f32 * 6.0;
    rounded(2.0, 2.0, day_width + pips + 11.0, 11.0, PANEL);
    write(&day, 5.0, 10.0, PAPER);
    for pip in 0..max_energy {
        let color = if pip < energy { ACCENT } else { EMPTY };
        rounded(day_width + 9.0 + pip as f32 * 6.0, 4.5, 5.0, 6.0, color);
    }

    let money = text::money(pesos, dollars);
    let money_width = text_width(&money) + 6.0;
    let left = (GAME_WIDTH - money_width - 2.0).floor();
    rounded(left, 2.0, money_width, 11.0, PANEL);
    write(&money, left + 3.0, 10.0, PAPER);
}

/// What to do next, centered at the bottom of the screen.
pub fn draw_hint(message: &str) {
    let width = text_width(message) + 12.0;
    let left = ((GAME_WIDTH - width) / 2.0).floor();
    let top = GAME_HEIGHT - 13.0;
    rounded(left, top, width, 11.0, PANEL);
    draw_rectangle(left + 3.0, top + 4.0, 3.0, 3.0, ACCENT);
    write(message, left + 9.0, top + 8.0, PAPER);
}

/// A dialog box over the bottom of the screen.
pub fn draw_dialog(message: &str) {
    const HEIGHT: f32 = 44.0;
    const LINE_HEIGHT: f32 = 11.0;
    let top = GAME_HEIGHT - HEIGHT - 2.0;
    frame(4.0, top, GAME_WIDTH - 8.0, HEIGHT);
    for (index, line) in message.lines().enumerate() {
        // The y coordinate of text is its baseline, not its top.
        write(line, 14.0, top + 15.0 + index as f32 * LINE_HEIGHT, INK);
    }
    // The "press to continue" arrow.
    let (x, y) = (GAME_WIDTH - 17.0, top + HEIGHT - 9.0);
    draw_triangle(vec2(x, y), vec2(x + 7.0, y), vec2(x + 3.5, y + 4.0), FRAME);
}

/// The screen shown after buying the house.
pub fn draw_ending(message: &str) {
    draw_rectangle(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT, INK);
    frame(6.0, 6.0, GAME_WIDTH - 12.0, GAME_HEIGHT - 12.0);
    for (index, line) in message.lines().enumerate() {
        let x = ((GAME_WIDTH - text_width(line)) / 2.0).round();
        write(line, x, 42.0 + index as f32 * 14.0, INK);
    }
}
