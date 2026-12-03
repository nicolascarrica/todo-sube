mod game;
mod map;
mod player;
mod text;
mod tile;

use game::{Game, State};
use macroquad::prelude::*;
use map::{MAP_COLS, MAP_ROWS};
use player::{Direction, Player};
use tile::Tile;

/// Size of one tile in game pixels.
const TILE_SIZE: f32 = 16.0;

/// Virtual screen size in game pixels: 160x144, like the original Game Boy.
const GAME_WIDTH: f32 = MAP_COLS as f32 * TILE_SIZE;
const GAME_HEIGHT: f32 = MAP_ROWS as f32 * TILE_SIZE;

/// How many times bigger than the virtual screen the window starts.
const INITIAL_SCALE: f32 = 4.0;

/// Builds a color from 0-255 values. `const fn` so it can be used in constants.
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

// Classic Game Boy palette, darkest to lightest.
const DARKEST: Color = rgb(0x0f, 0x38, 0x0f);
const DARK: Color = rgb(0x30, 0x62, 0x30);
const LIGHT: Color = rgb(0x8b, 0xac, 0x0f);
const LIGHTEST: Color = rgb(0x9b, 0xbc, 0x0f);

/// How many animation steps the water advances per second.
const WAVE_STEPS_PER_SECOND: f64 = 2.0;

/// Horizontal shift of the waves at a given time, in whole pixels.
/// Cycles through 0, 1, 0, -1, so the waves sway and never leave their tile.
fn wave_offset(time: f64) -> f32 {
    const SWAY: [f32; 4] = [0.0, 1.0, 0.0, -1.0];
    let step = (time * WAVE_STEPS_PER_SECOND) as usize;
    SWAY[step % SWAY.len()]
}

/// Draws one tile with its top-left corner at (x, y), in pixels.
/// `time` is the seconds since the game started, used by animated tiles.
/// Placeholder shapes until we have real sprites. Some tiles share a base color,
/// so they get an extra detail to tell them apart.
fn draw_tile(tile: Tile, x: f32, y: f32, time: f64) {
    match tile {
        Tile::Street => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHT),
        Tile::Sidewalk => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHTEST),
        Tile::Grass => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHT);
            // Three tufts: two blades and a base each.
            for (dx, dy) in [(2.0, 2.0), (10.0, 6.0), (4.0, 11.0)] {
                draw_rectangle(x + dx, y + dy, 1.0, 2.0, DARK);
                draw_rectangle(x + dx + 3.0, y + dy, 1.0, 2.0, DARK);
                draw_rectangle(x + dx + 1.0, y + dy + 2.0, 2.0, 1.0, DARK);
            }
        }
        Tile::Wall => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, DARKEST),
        Tile::Water => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, DARK);
            // Two small waves: a crest with a lower step on each side.
            let sway = wave_offset(time);
            for (dx, dy) in [(1.0, 3.0), (7.0, 10.0)] {
                let dx = dx + sway;
                draw_rectangle(x + dx, y + dy + 1.0, 2.0, 1.0, LIGHTEST);
                draw_rectangle(x + dx + 2.0, y + dy, 4.0, 1.0, LIGHTEST);
                draw_rectangle(x + dx + 6.0, y + dy + 1.0, 2.0, 1.0, LIGHTEST);
            }
        }
        Tile::Door => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHTEST);
            // A dark rectangle in the middle, like an open doorway.
            draw_rectangle(x + 4.0, y + 2.0, 8.0, 14.0, DARKEST);
        }
    }
}

/// Placeholder player: a dark body with a light face, visible on every walkable tile.
fn draw_player(player: Player) {
    let x = player.column as f32 * TILE_SIZE;
    let y = player.row as f32 * TILE_SIZE;
    draw_rectangle(x + 3.0, y + 1.0, 10.0, 14.0, DARKEST);
    draw_rectangle(x + 5.0, y + 3.0, 6.0, 4.0, LIGHTEST);
}

/// Draws a dialog box over the bottom of the virtual screen.
fn draw_dialog(message: &str) {
    const HEIGHT: f32 = 48.0;
    const LINE_HEIGHT: f32 = 12.0;
    const FONT_SIZE: f32 = 16.0;
    let top = GAME_HEIGHT - HEIGHT;

    // A dark border with a light inside.
    draw_rectangle(0.0, top, GAME_WIDTH, HEIGHT, DARKEST);
    draw_rectangle(2.0, top + 2.0, GAME_WIDTH - 4.0, HEIGHT - 4.0, LIGHTEST);

    for (index, line) in message.lines().enumerate() {
        // The y coordinate of text is its baseline, not its top.
        let baseline = top + 14.0 + index as f32 * LINE_HEIGHT;
        draw_text(line, 6.0, baseline, FONT_SIZE, DARKEST);
    }
}

/// Whether the player pressed a key that confirms or closes something.
fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}

/// Returns the direction of the arrow key pressed during this frame, if any.
fn pressed_direction() -> Option<Direction> {
    if is_key_pressed(KeyCode::Up) {
        Some(Direction::Up)
    } else if is_key_pressed(KeyCode::Down) {
        Some(Direction::Down)
    } else if is_key_pressed(KeyCode::Left) {
        Some(Direction::Left)
    } else if is_key_pressed(KeyCode::Right) {
        Some(Direction::Right)
    } else {
        None
    }
}

/// Draws the virtual screen onto the window, centered and scaled by a whole number
/// so every game pixel has the same size. The unused area stays black.
fn draw_to_window(screen: &Texture2D) {
    let fit = f32::min(screen_width() / GAME_WIDTH, screen_height() / GAME_HEIGHT);
    let scale = fit.floor().max(1.0);
    let size = vec2(GAME_WIDTH * scale, GAME_HEIGHT * scale);
    let x = ((screen_width() - size.x) / 2.0).floor();
    let y = ((screen_height() - size.y) / 2.0).floor();

    draw_texture_ex(
        screen,
        x,
        y,
        WHITE, // White means "no tint".
        DrawTextureParams {
            dest_size: Some(size),
            flip_y: true, // Render targets are stored upside down.
            ..Default::default()
        },
    );
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Todo Sube".to_owned(),
        window_width: (GAME_WIDTH * INITIAL_SCALE) as i32,
        window_height: (GAME_HEIGHT * INITIAL_SCALE) as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new(map::neighborhood(), Player::new(1, 5));

    // Off-screen canvas where the whole game is drawn at its real, small size.
    let canvas = render_target(GAME_WIDTH as u32, GAME_HEIGHT as u32);
    canvas.texture.set_filter(FilterMode::Nearest); // Keep pixels sharp when scaling.

    let mut canvas_camera =
        Camera2D::from_display_rect(Rect::new(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT));
    canvas_camera.render_target = Some(canvas.clone());

    loop {
        if let Some(direction) = pressed_direction() {
            game.walk(direction);
        }
        if confirm_pressed() {
            game.confirm();
        }

        // 1. Draw the game onto the canvas, in game pixels.
        set_camera(&canvas_camera);
        clear_background(LIGHTEST);

        let time = get_time();
        for (y, row) in game.map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                draw_tile(*tile, x as f32 * TILE_SIZE, y as f32 * TILE_SIZE, time);
            }
        }

        draw_player(game.player);
        match game.state {
            State::Walking => {}
            State::Reading { message } => draw_dialog(message),
        }

        // 2. Draw the canvas onto the window, scaled up.
        set_default_camera();
        clear_background(BLACK);
        draw_to_window(&canvas.texture);

        next_frame().await;
    }
}
