//! All drawing code. It reads the game state and never changes it.
//!
//! Art: "RPG Urban Pack" by Kenney (www.kenney.nl), CC0.

use macroquad::prelude::*;

use crate::map::{Map, MAP_COLS, MAP_ROWS};
use crate::player::Direction;
use crate::tile::Tile;

/// Size of one tile in game pixels.
const TILE_SIZE: f32 = 16.0;

/// Virtual screen size in game pixels: 240x160, like the Game Boy Advance.
pub const GAME_WIDTH: f32 = MAP_COLS as f32 * TILE_SIZE;
pub const GAME_HEIGHT: f32 = MAP_ROWS as f32 * TILE_SIZE;

/// Number of tiles in each row of the tile sheet.
const SHEET_COLUMNS: usize = 27;

// Positions in the tile sheet, counted left to right, top to bottom, starting at 0.
const STREET: usize = 441;
const SIDEWALK: usize = 36;
const TREE: usize = 238;
const DOOR: usize = 339;
// Top-left tile of a 3x3 block: corners, edges and center.
const LAWN_BLOCK: usize = 0;
const POND_BLOCK: usize = 170;
// Buildings: left tile of a row of three (left, middle, right).
const TAN_ROOF_TOP: usize = 81;
const TAN_ROOF_BOTTOM: usize = 135;
const GRAY_ROOF_TOP: usize = 89;
const GRAY_ROOF_BOTTOM: usize = 143;
const ORANGE_FRONT: usize = 206;
const RED_FRONT: usize = 98;
const WINDOW: usize = 364;
const PLAYER_LEFT: usize = 23;
const PLAYER_DOWN: usize = 24;
const PLAYER_UP: usize = 25;
const PLAYER_RIGHT: usize = 26;

/// How many animation steps the water advances per second.
const WAVE_STEPS_PER_SECOND: f64 = 2.0;

const DIALOG_BORDER: Color = Color::new(0.17, 0.18, 0.26, 1.0);
const DIALOG_FILL: Color = Color::new(0.96, 0.96, 0.93, 1.0);
const FOAM: Color = Color::new(1.0, 1.0, 1.0, 0.6);

/// The image that holds every tile and character.
pub struct TileSheet {
    texture: Texture2D,
}

impl TileSheet {
    /// Loads the sheet. The image is embedded in the executable, so it also works on the web.
    pub fn load() -> Self {
        let bytes = include_bytes!("../assets/Tilemap/tilemap_packed.png");
        let texture = Texture2D::from_file_with_format(bytes, None);
        texture.set_filter(FilterMode::Nearest);
        TileSheet { texture }
    }

    /// Draws the tile at `index` with its top-left corner at (x, y).
    fn draw(&self, index: usize, x: f32, y: f32) {
        let column = (index % SHEET_COLUMNS) as f32;
        let row = (index / SHEET_COLUMNS) as f32;
        let source = Rect::new(column * TILE_SIZE, row * TILE_SIZE, TILE_SIZE, TILE_SIZE);
        draw_texture_ex(
            &self.texture,
            x,
            y,
            WHITE, // White means "no tint".
            DrawTextureParams {
                source: Some(source),
                ..Default::default()
            },
        );
    }

    /// Draws one map cell. The map is needed because edges depend on the neighbors.
    /// `time` is the seconds since the game started.
    pub fn draw_tile(&self, map: &Map, tile: Tile, column: usize, row: usize, time: f64) {
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        match tile {
            Tile::Street => self.draw(STREET, x, y),
            Tile::Sidewalk => self.draw(SIDEWALK, x, y),
            Tile::Grass => {
                self.draw(SIDEWALK, x, y); // Shows through the rounded corners.
                self.draw_area(map, LAWN_BLOCK, column, row);
            }
            Tile::Water => {
                self.draw(SIDEWALK, x, y);
                self.draw_area(map, POND_BLOCK, column, row);
                draw_waves(x, y, time);
            }
            Tile::Tree => {
                self.draw(SIDEWALK, x, y);
                self.draw(TREE, x, y);
            }
            Tile::Wall | Tile::Door => self.draw_building(map, column, row),
        }
    }

    /// Draws part of a lawn or pond, picking the corner, edge or center tile of `block`.
    fn draw_area(&self, map: &Map, block: usize, column: usize, row: usize) {
        let tile = map[row][column];
        let sides = Sides::find(map, column, row, |other| other == tile);
        let index = block + sides.vertical() * SHEET_COLUMNS + sides.horizontal();
        self.draw(index, column as f32 * TILE_SIZE, row as f32 * TILE_SIZE);
    }

    /// Draws part of a building: its lowest row is the front, the rest is roof.
    fn draw_building(&self, map: &Map, column: usize, row: usize) {
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        let sides = Sides::find(map, column, row, is_building);
        // Buildings on each half of the map get a different style.
        let (roof_top, roof_bottom, front) = if column < MAP_COLS / 2 {
            (TAN_ROOF_TOP, TAN_ROOF_BOTTOM, ORANGE_FRONT)
        } else {
            (GRAY_ROOF_TOP, GRAY_ROOF_BOTTOM, RED_FRONT)
        };

        let is_front = !sides.below;
        let base = if is_front {
            front
        } else if !sides.above {
            roof_top
        } else {
            roof_bottom
        };
        self.draw(base + sides.horizontal(), x, y);

        if map[row][column] == Tile::Door {
            self.draw(DOOR, x, y);
        } else if is_front {
            self.draw(WINDOW, x, y);
        }
    }

    /// Draws the player. `position` is in tiles and may be fractional mid-step.
    /// `frame` is 0 when standing, 1 or 2 while walking.
    pub fn draw_player(&self, facing: Direction, position: (f32, f32), frame: usize) {
        let standing = match facing {
            Direction::Down => PLAYER_DOWN,
            Direction::Up => PLAYER_UP,
            Direction::Left => PLAYER_LEFT,
            Direction::Right => PLAYER_RIGHT,
        };
        // Walking frames are on the rows below the standing one.
        let index = standing + frame * SHEET_COLUMNS;
        // Whole pixels only, so the art does not shimmer.
        let x = (position.0 * TILE_SIZE).round();
        let y = (position.1 * TILE_SIZE).round();
        self.draw(index, x, y);
    }
}

fn is_building(tile: Tile) -> bool {
    matches!(tile, Tile::Wall | Tile::Door)
}

/// Which of the four neighbors of a cell belong to the same area.
struct Sides {
    above: bool,
    below: bool,
    left: bool,
    right: bool,
}

impl Sides {
    fn find(map: &Map, column: usize, row: usize, same: impl Fn(Tile) -> bool) -> Self {
        let check = |column: Option<usize>, row: Option<usize>| match (column, row) {
            (Some(column), Some(row)) => map
                .get(row)
                .and_then(|tiles| tiles.get(column))
                .is_some_and(|tile| same(*tile)),
            _ => false,
        };
        Sides {
            above: check(Some(column), row.checked_sub(1)),
            below: check(Some(column), Some(row + 1)),
            left: check(column.checked_sub(1), Some(row)),
            right: check(Some(column + 1), Some(row)),
        }
    }

    /// Column inside a 3x3 block: 0 left edge, 1 middle, 2 right edge.
    fn horizontal(&self) -> usize {
        if !self.left {
            0
        } else if !self.right {
            2
        } else {
            1
        }
    }

    /// Row inside a 3x3 block: 0 top edge, 1 middle, 2 bottom edge.
    fn vertical(&self) -> usize {
        if !self.above {
            0
        } else if !self.below {
            2
        } else {
            1
        }
    }
}

/// Horizontal shift of the waves at a given time, in whole pixels.
/// Cycles through 0, 1, 0, -1, so the waves sway and never leave their tile.
fn wave_offset(time: f64) -> f32 {
    const SWAY: [f32; 4] = [0.0, 1.0, 0.0, -1.0];
    let step = (time * WAVE_STEPS_PER_SECOND) as usize;
    SWAY[step % SWAY.len()]
}

/// Two small animated waves on top of a water tile.
fn draw_waves(x: f32, y: f32, time: f64) {
    let sway = wave_offset(time);
    for (dx, dy) in [(1.0, 3.0), (7.0, 10.0)] {
        let dx = dx + sway;
        draw_rectangle(x + dx, y + dy + 1.0, 2.0, 1.0, FOAM);
        draw_rectangle(x + dx + 2.0, y + dy, 4.0, 1.0, FOAM);
        draw_rectangle(x + dx + 6.0, y + dy + 1.0, 2.0, 1.0, FOAM);
    }
}

/// Draws a dialog box over the bottom of the virtual screen.
pub fn draw_dialog(message: &str) {
    const HEIGHT: f32 = 48.0;
    const LINE_HEIGHT: f32 = 12.0;
    const FONT_SIZE: f32 = 16.0;
    let top = GAME_HEIGHT - HEIGHT;

    // A dark border with a light inside.
    draw_rectangle(0.0, top, GAME_WIDTH, HEIGHT, DIALOG_BORDER);
    draw_rectangle(2.0, top + 2.0, GAME_WIDTH - 4.0, HEIGHT - 4.0, DIALOG_FILL);

    for (index, line) in message.lines().enumerate() {
        // The y coordinate of text is its baseline, not its top.
        let baseline = top + 14.0 + index as f32 * LINE_HEIGHT;
        draw_text(line, 8.0, baseline, FONT_SIZE, DIALOG_BORDER);
    }
}

/// Draws the virtual screen onto the window, centered and scaled by a whole number
/// so every game pixel has the same size. The unused area stays black.
pub fn draw_to_window(screen: &Texture2D) {
    let fit = f32::min(screen_width() / GAME_WIDTH, screen_height() / GAME_HEIGHT);
    let scale = fit.floor().max(1.0);
    let size = vec2(GAME_WIDTH * scale, GAME_HEIGHT * scale);
    let x = ((screen_width() - size.x) / 2.0).floor();
    let y = ((screen_height() - size.y) / 2.0).floor();

    draw_texture_ex(
        screen,
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            flip_y: true, // Render targets are stored upside down.
            ..Default::default()
        },
    );
}
