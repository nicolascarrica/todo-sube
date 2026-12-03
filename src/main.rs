mod tile;

use macroquad::prelude::*;
use tile::Tile;

/// Size of one tile in game pixels.
const TILE_SIZE: f32 = 16.0;

/// Map size in tiles.
const MAP_COLS: usize = 10;
const MAP_ROWS: usize = 9;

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

/// Draws one tile with its top-left corner at (x, y), in pixels.
/// Placeholder shapes until we have real sprites. Some tiles share a base color,
/// so they get an extra detail to tell them apart.
fn draw_tile(tile: Tile, x: f32, y: f32) {
    match tile {
        Tile::Street => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHT),
        Tile::Sidewalk => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHTEST),
        Tile::Grass => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, DARK),
        Tile::Wall => draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, DARKEST),
        Tile::Water => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, DARK);
            // A light stripe, like a wave.
            draw_rectangle(x, y + 6.0, TILE_SIZE, 4.0, LIGHT);
        }
        Tile::Door => {
            draw_rectangle(x, y, TILE_SIZE, TILE_SIZE, LIGHTEST);
            // A dark rectangle in the middle, like an open doorway.
            draw_rectangle(x + 4.0, y + 2.0, 8.0, 14.0, DARKEST);
        }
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
    use Tile::*;

    // 9 rows of 10 columns: a small neighborhood. Kept as a visual grid, so no auto-format.
    #[rustfmt::skip]
    let map: [[Tile; MAP_COLS]; MAP_ROWS] = [
        [Wall, Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall],
        [Wall, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Wall],
        [Wall, Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Grass,    Grass,    Sidewalk, Wall],
        [Wall, Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Grass,    Grass,    Sidewalk, Wall],
        [Wall, Sidewalk, Wall,     Door,     Wall,     Sidewalk, Sidewalk, Sidewalk, Sidewalk, Wall],
        [Wall, Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Wall],
        [Wall, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Water,    Water,    Sidewalk, Wall],
        [Wall, Grass,    Grass,    Grass,    Sidewalk, Sidewalk, Water,    Water,    Sidewalk, Wall],
        [Wall, Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall,     Wall],
    ];

    // Off-screen canvas where the whole game is drawn at its real, small size.
    let canvas = render_target(GAME_WIDTH as u32, GAME_HEIGHT as u32);
    canvas.texture.set_filter(FilterMode::Nearest); // Keep pixels sharp when scaling.

    let mut canvas_camera =
        Camera2D::from_display_rect(Rect::new(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT));
    canvas_camera.render_target = Some(canvas.clone());

    loop {
        // 1. Draw the game onto the canvas, in game pixels.
        set_camera(&canvas_camera);
        clear_background(LIGHTEST);

        for (y, row) in map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                draw_tile(*tile, x as f32 * TILE_SIZE, y as f32 * TILE_SIZE);
            }
        }

        // 2. Draw the canvas onto the window, scaled up.
        set_default_camera();
        clear_background(BLACK);
        draw_to_window(&canvas.texture);

        next_frame().await;
    }
}
