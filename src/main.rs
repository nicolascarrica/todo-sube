mod encounter;
mod errand;
mod game;
mod map;
mod player;
mod render;
mod text;
mod tile;
mod wallet;

use game::{Game, State, NEIGHBOR};
use macroquad::prelude::*;
use macroquad::rand;
use player::{Direction, Player};
use render::{TileSheet, GAME_HEIGHT, GAME_WIDTH};

/// How many times bigger than the virtual screen the window starts.
const INITIAL_SCALE: f32 = 4.0;

/// Whether the player pressed a key that confirms or closes something.
fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}

const ARROWS: [(KeyCode, Direction); 4] = [
    (KeyCode::Up, Direction::Up),
    (KeyCode::Down, Direction::Down),
    (KeyCode::Left, Direction::Left),
    (KeyCode::Right, Direction::Right),
];

/// The arrow key pressed during this frame, if any.
fn pressed_arrow() -> Option<Direction> {
    ARROWS
        .iter()
        .find(|(key, _)| is_key_pressed(*key))
        .map(|(_, direction)| *direction)
}

/// The arrow key being used to walk. A new press wins over held keys.
fn direction_input() -> Option<Direction> {
    pressed_arrow().or_else(|| {
        ARROWS
            .iter()
            .find(|(key, _)| is_key_down(*key))
            .map(|(_, direction)| *direction)
    })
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
    let sheet = TileSheet::load();
    rand::srand(macroquad::miniquad::date::now() as u64);

    // Off-screen canvas where the whole game is drawn at its real, small size.
    let canvas = render_target(GAME_WIDTH as u32, GAME_HEIGHT as u32);
    canvas.texture.set_filter(FilterMode::Nearest); // Keep pixels sharp when scaling.

    let mut canvas_camera =
        Camera2D::from_display_rect(Rect::new(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT));
    canvas_camera.render_target = Some(canvas.clone());

    loop {
        game.update(get_frame_time());
        if let Some(direction) = direction_input() {
            game.walk(direction);
        }
        // Menus react to new presses only, not to held keys.
        if let Some(direction) = pressed_arrow() {
            game.navigate(direction);
        }
        if confirm_pressed() {
            game.confirm((rand::gen_range(0, 100), rand::gen_range(0, 100)));
        }

        // 1. Draw the game onto the canvas, in game pixels.
        set_camera(&canvas_camera);
        clear_background(BLACK);

        let time = get_time();
        for (row, tiles) in game.map.iter().enumerate() {
            for (column, tile) in tiles.iter().enumerate() {
                sheet.draw_tile(&game.map, *tile, column, row, time);
            }
        }

        sheet.draw_neighbor(NEIGHBOR);
        sheet.draw_player(
            game.player.facing,
            game.visual_position(),
            game.walk_frame(),
        );
        render::draw_money(game.wallet.balance());
        match game.state {
            State::Walking => {}
            State::Reading { message, .. } => render::draw_dialog(message),
            State::Fighting(fight) => sheet.draw_encounter(&fight),
        }

        // 2. Draw the canvas onto the window, scaled up.
        set_default_camera();
        clear_background(BLACK);
        render::draw_to_window(&canvas.texture);

        next_frame().await;
    }
}
