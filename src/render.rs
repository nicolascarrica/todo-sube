//! All drawing code. It reads the game state and never changes it.
//!
//! Art: "RPG Urban Pack" by Kenney (www.kenney.nl), CC0.

use macroquad::prelude::*;

use crate::camera::camera_start;
use crate::encounter::{Action, Encounter, Phase, MAX_PAPERWORK, MAX_PATIENCE};
use crate::game::{Follower, Game, CHANGER, NEIGHBOR};
use crate::map::{Map, MAP_COLS, MAP_ROWS};
use crate::player::Direction;
use crate::street::{Passerby, Stranger};
use crate::text;
use crate::tile::{Facade, Prop, Tile};
use crate::ui::{self, CANVAS_SCALE};
use crate::vehicle::Vehicle;

/// Size of one tile in game pixels.
const TILE_SIZE: f32 = 16.0;

/// Virtual screen size in game pixels: 240x160, like the Game Boy Advance.
pub const GAME_WIDTH: f32 = 240.0;
pub const GAME_HEIGHT: f32 = 160.0;

/// Number of tiles in each row of the tile sheet.
const SHEET_COLUMNS: usize = 27;

// Positions in the tile sheet, counted left to right, top to bottom, starting at 0.
const STREET: usize = 441;
const SIDEWALK: usize = 36;
const LANE: usize = 433;
const CROSSWALK: usize = 432;
const TREE: usize = 238;
// Props. Tall ones also use the tile right above in the sheet.
const LAMP: usize = 191;
const BENCH: usize = 381;
const BIN: usize = 279;
const BUS_STOP: usize = 195;
const YELLOW_CAR: usize = 422;
const RED_CAR: usize = 476;
// Top-left tile of a 3x3 block: corners, edges and center.
const LAWN_BLOCK: usize = 0;
const POND_BLOCK: usize = 170;
const LAWN_CENTER: usize = LAWN_BLOCK + SHEET_COLUMNS + 1;
// Sidewalk with curbs, top-left tile of a 3x3 block.
const SIDEWALK_BLOCK: usize = 8;
const VERTICAL_LANE: usize = 462;
const VERTICAL_CROSSWALK: usize = 435;
const TRAFFIC_LIGHT: usize = 408;
const MAILBOX: usize = 305;
const HYDRANT: usize = 278;
const CRATE: usize = 301;
const FENCE: usize = 383;
const WOMAN: usize = 348;
const WORKER: usize = 186;
const BUILDER: usize = 267;
const GREEN_CAR: usize = 426;
const YELLOW_VAN: usize = 425;
const RED_VAN: usize = 479;
const CHANGER_SPRITE: usize = 429;
// The player's car: side view is two tiles wide, the others one. All two tall.
const CAR_SIDE: usize = 474;
const CAR_FRONT: usize = 476;
const CAR_BACK: usize = 479;
// Roofs: the top and bottom rows of a deep roof, and a one-row roof.
// Each is the left tile of a row of three (left, middle, right).
const TAN_ROOF: [usize; 3] = [81, 135, 138];
const GRAY_ROOF: [usize; 3] = [89, 143, 146];
// Walls, top floor, middle floor and ground floor, again left tiles.
const RED_WALL: [usize; 3] = [17, 44, 98];
const ORANGE_WALL: [usize; 3] = [125, 152, 206];
const AWNING: usize = 328;
const SHOP_WINDOW: usize = 386;
const ROOF_VENT: usize = 333;
const PLAYER_LEFT: usize = 23;
const PLAYER_DOWN: usize = 24;
const PLAYER_UP: usize = 25;
const PLAYER_RIGHT: usize = 26;
const CLERK: usize = 240;
const NEIGHBOR_SPRITE: usize = 105;
// People on the street. A "!" over their head sets them apart from bystanders.
const SELLER_SPRITE: usize = 429;
const FIXER_SPRITE: usize = 186;
const SNATCHER_SPRITE: usize = 348;
const MASK: Color = Color::new(0.10, 0.10, 0.14, 1.0);

/// How many animation steps the water advances per second.
const WAVE_STEPS_PER_SECOND: f64 = 2.0;

const ENCOUNTER_BACKGROUND: Color = Color::new(0.74, 0.82, 0.86, 1.0);
const COUNTER: Color = Color::new(0.55, 0.37, 0.25, 1.0);
const METER: Color = Color::new(0.25, 0.75, 0.45, 1.0);
const FOAM: Color = Color::new(1.0, 1.0, 1.0, 0.6);

/// The windows of a ground floor.
#[derive(Clone, Copy)]
enum Window {
    /// The same window in every cell.
    One(usize),
    /// A wide shop front that spans the building.
    Shop,
}

/// The tiles that give a building its style.
struct Look {
    roof: [usize; 3],
    wall: [usize; 3],
    /// How many rows of the building are wall; the rows above them are roof.
    floors: usize,
    door: usize,
    window: Window,
    upper_window: usize,
    awning: bool,
    vent: bool,
}

fn look(facade: Facade) -> Look {
    match facade {
        Facade::House => Look {
            roof: TAN_ROOF,
            wall: ORANGE_WALL,
            floors: 1,
            door: 283,
            window: Window::One(445),
            upper_window: 445,
            awning: false,
            vent: false,
        },
        Facade::Kiosk => Look {
            roof: GRAY_ROOF,
            wall: RED_WALL,
            floors: 1,
            door: 255,
            window: Window::Shop,
            upper_window: 364,
            awning: true,
            vent: false,
        },
        Facade::Office => Look {
            roof: GRAY_ROOF,
            wall: ORANGE_WALL,
            floors: 2,
            door: 339,
            window: Window::One(445),
            upper_window: 417,
            awning: false,
            vent: true,
        },
        Facade::Bank => Look {
            roof: GRAY_ROOF,
            wall: RED_WALL,
            floors: 2,
            door: 285,
            window: Window::One(363),
            upper_window: 336,
            awning: false,
            vent: true,
        },
        Facade::Apartments => Look {
            roof: TAN_ROOF,
            wall: ORANGE_WALL,
            floors: 3,
            door: 281,
            window: Window::One(445),
            upper_window: 444,
            awning: false,
            vent: true,
        },
        Facade::Pizzeria => Look {
            roof: TAN_ROOF,
            wall: RED_WALL,
            floors: 1,
            door: 284,
            window: Window::One(364),
            upper_window: 364,
            awning: true,
            vent: false,
        },
        Facade::Vet => Look {
            roof: GRAY_ROOF,
            wall: ORANGE_WALL,
            floors: 1,
            door: 285,
            window: Window::Shop,
            upper_window: 445,
            awning: false,
            vent: false,
        },
        Facade::Agency => Look {
            roof: TAN_ROOF,
            wall: ORANGE_WALL,
            floors: 1,
            door: 255,
            window: Window::Shop,
            upper_window: 445,
            awning: true,
            vent: false,
        },
        Facade::Quiniela => Look {
            roof: GRAY_ROOF,
            wall: RED_WALL,
            floors: 1,
            door: 282,
            window: Window::One(391),
            upper_window: 364,
            awning: true,
            vent: false,
        },
        Facade::Realty => Look {
            roof: TAN_ROOF,
            wall: RED_WALL,
            floors: 2,
            door: 285,
            window: Window::One(364),
            upper_window: 337,
            awning: false,
            vent: false,
        },
        Facade::Market => Look {
            roof: GRAY_ROOF,
            wall: ORANGE_WALL,
            floors: 1,
            door: 285,
            window: Window::Shop,
            upper_window: 445,
            awning: true,
            vent: false,
        },
        Facade::Ph => Look {
            roof: GRAY_ROOF,
            wall: RED_WALL,
            floors: 1,
            door: 282,
            window: Window::One(363),
            upper_window: 336,
            awning: false,
            vent: true,
        },
        Facade::Duplex => Look {
            roof: TAN_ROOF,
            wall: ORANGE_WALL,
            floors: 2,
            door: 283,
            window: Window::One(444),
            upper_window: 445,
            awning: false,
            vent: false,
        },
        Facade::Cottage => Look {
            roof: TAN_ROOF,
            wall: ORANGE_WALL,
            floors: 1,
            door: 284,
            window: Window::One(391),
            upper_window: 445,
            awning: false,
            vent: false,
        },
        Facade::Chalet => Look {
            roof: TAN_ROOF,
            wall: RED_WALL,
            floors: 1,
            door: 283,
            window: Window::One(391),
            upper_window: 336,
            awning: false,
            vent: false,
        },
    }
}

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
        self.draw_scaled(index, x, y, 1.0);
    }

    /// Like `draw`, but `scale` times bigger.
    fn draw_scaled(&self, index: usize, x: f32, y: f32, scale: f32) {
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
                dest_size: Some(vec2(TILE_SIZE * scale, TILE_SIZE * scale)),
                ..Default::default()
            },
        );
    }

    /// Draws the whole neighborhood and the people in it, back to front, so that
    /// tall things cover whoever stands behind them.
    pub fn draw_world(&self, game: &Game, dogs: &DogSheet, wheels: &WheelSheets, time: f64) {
        let map = &game.map;
        let position = game.visual_position();
        let followers = game.followers();
        let loose = game.dogs.and_then(|walk| walk.loose_dog().zip(walk.loose));
        for (row, tiles) in map.iter().enumerate() {
            for (column, tile) in tiles.iter().enumerate() {
                self.draw_ground(map, *tile, column, row, time);
            }
        }

        let player_row = position.1.round() as usize;
        for (row, tiles) in map.iter().enumerate() {
            for (column, tile) in tiles.iter().enumerate() {
                self.draw_object(*tile, column, row);
            }
            if row == NEIGHBOR.1 {
                self.draw_person(NEIGHBOR_SPRITE, NEIGHBOR);
            }
            if let Some(passerby) = game.passerby.filter(|passerby| passerby.at.1 == row) {
                self.draw_passerby(passerby);
            }
            if game.changer_open && row == CHANGER.1 {
                self.draw_person(CHANGER_SPRITE, CHANGER);
            }
            if let Some((dog, at)) = loose.filter(|(_, at)| at.1 == row) {
                dogs.draw_sitting(dog, (at.0 as f32, at.1 as f32), false, time);
            }
            for follower in &followers {
                if follower.position.1.round() as usize == row {
                    dogs.draw_follower(follower, time);
                }
            }
            if row == player_row {
                if game.is_driving() {
                    self.draw_car(game.player.facing, position);
                } else if let Some(vehicle) = game.riding() {
                    // Seated: a bit higher, legs still, with the bike in front.
                    let seated = (position.0, position.1 - BIKE_SEAT_HEIGHT / TILE_SIZE);
                    self.draw_player(game.player.facing, seated, 0);
                    wheels.draw(vehicle, game.player.facing, position);
                } else {
                    self.draw_player(game.player.facing, position, game.walk_frame());
                }
            }
        }

        draw_signs(map);
        if let Some(passerby) = game.passerby {
            let (column, row) = passerby.at;
            let x = column as f32 * TILE_SIZE + 3.0;
            ui::tag("!", x, row as f32 * TILE_SIZE - 11.0);
        }
    }

    fn draw_passerby(&self, passerby: Passerby) {
        let (column, row) = passerby.at;
        let (x, y) = (column as f32 * TILE_SIZE, row as f32 * TILE_SIZE);
        match passerby.kind {
            Stranger::CryptoSeller => self.draw(SELLER_SPRITE, x, y),
            Stranger::Fixer => self.draw(FIXER_SPRITE, x, y),
            Stranger::Snatcher => {
                self.draw(SNATCHER_SPRITE, x, y);
                // A cartoon burglar's mask, with two eye holes.
                draw_rectangle(x + 4.0, y + 7.0, 8.0, 3.0, MASK);
                draw_rectangle(x + 6.0, y + 8.0, 1.0, 1.0, WHITE);
                draw_rectangle(x + 9.0, y + 8.0, 1.0, 1.0, WHITE);
            }
        }
    }

    /// Draws the flat part of a cell. The map is needed because edges depend on the
    /// neighbors. `time` is the seconds since the game started.
    fn draw_ground(&self, map: &Map, tile: Tile, column: usize, row: usize, time: f64) {
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        match tile {
            Tile::Street => self.draw(STREET, x, y),
            Tile::Lane => self.draw(LANE, x, y),
            Tile::Crosswalk => self.draw(CROSSWALK, x, y),
            Tile::VerticalLane => self.draw(VERTICAL_LANE, x, y),
            Tile::VerticalCrosswalk => self.draw(VERTICAL_CROSSWALK, x, y),
            Tile::Sidewalk | Tile::Tree => self.draw_sidewalk(map, column, row),
            Tile::Grass => {
                self.draw(SIDEWALK, x, y); // Shows through the rounded corners.
                self.draw_area(map, LAWN_BLOCK, column, row);
            }
            Tile::Water => {
                self.draw(LAWN_CENTER, x, y); // Ponds sit inside lawns.
                self.draw_area(map, POND_BLOCK, column, row);
                draw_waves(x, y, time);
            }
            Tile::Wall(_) | Tile::Door(_) => self.draw_building(map, column, row),
            Tile::Prop(prop) => match prop {
                // Cars are parked on the street, the rest stands on the sidewalk.
                Prop::YellowCar
                | Prop::RedCar
                | Prop::GreenCar
                | Prop::YellowVan
                | Prop::RedVan => self.draw(STREET, x, y),
                Prop::Lamp
                | Prop::Bench
                | Prop::Bin
                | Prop::BusStop
                | Prop::TrafficLight
                | Prop::Mailbox
                | Prop::Hydrant
                | Prop::Crate
                | Prop::Fence
                | Prop::Woman
                | Prop::Worker
                | Prop::Builder => self.draw_sidewalk(map, column, row),
            },
        }
    }

    /// Draws sidewalk, with a curb on the sides that touch the road.
    fn draw_sidewalk(&self, map: &Map, column: usize, row: usize) {
        let sides = Sides::find(map, column, row, |other| !is_road(other));
        let index = SIDEWALK_BLOCK + sides.vertical() * SHEET_COLUMNS + sides.horizontal();
        self.draw(index, column as f32 * TILE_SIZE, row as f32 * TILE_SIZE);
    }

    /// Draws whatever stands on top of a cell.
    fn draw_object(&self, tile: Tile, column: usize, row: usize) {
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        match tile {
            Tile::Tree => self.draw(TREE, x, y),
            Tile::Prop(prop) => match prop {
                Prop::Bench => self.draw(BENCH, x, y),
                Prop::Bin => self.draw(BIN, x, y),
                Prop::Lamp => self.draw_tall(LAMP, x, y),
                Prop::BusStop => self.draw_tall(BUS_STOP, x, y),
                Prop::YellowCar => self.draw_tall(YELLOW_CAR, x, y),
                Prop::RedCar => self.draw_tall(RED_CAR, x, y),
                Prop::TrafficLight => self.draw(TRAFFIC_LIGHT, x, y),
                Prop::Mailbox => self.draw(MAILBOX, x, y),
                Prop::Hydrant => self.draw(HYDRANT, x, y),
                Prop::Crate => self.draw(CRATE, x, y),
                Prop::Fence => self.draw(FENCE, x, y),
                Prop::Woman => self.draw(WOMAN, x, y),
                Prop::Worker => self.draw(WORKER, x, y),
                Prop::Builder => self.draw(BUILDER, x, y),
                Prop::GreenCar => self.draw_tall(GREEN_CAR, x, y),
                Prop::YellowVan => self.draw_tall(YELLOW_VAN, x, y),
                Prop::RedVan => self.draw_tall(RED_VAN, x, y),
            },
            Tile::Street
            | Tile::Lane
            | Tile::Crosswalk
            | Tile::VerticalLane
            | Tile::VerticalCrosswalk
            | Tile::Sidewalk
            | Tile::Grass
            | Tile::Water
            | Tile::Wall(_)
            | Tile::Door(_) => {}
        }
    }

    /// Draws something two tiles tall whose bottom half is at `index` in the sheet.
    fn draw_tall(&self, index: usize, x: f32, y: f32) {
        self.draw(index - SHEET_COLUMNS, x, y - TILE_SIZE);
        self.draw(index, x, y);
    }

    /// Draws part of a lawn or pond, picking the corner, edge or center tile of `block`.
    fn draw_area(&self, map: &Map, block: usize, column: usize, row: usize) {
        let tile = map[row][column];
        // A lawn also continues into the water it surrounds.
        let sides = Sides::find(map, column, row, |other| {
            other == tile || (tile == Tile::Grass && other == Tile::Water)
        });
        let index = block + sides.vertical() * SHEET_COLUMNS + sides.horizontal();
        self.draw(index, column as f32 * TILE_SIZE, row as f32 * TILE_SIZE);
    }

    /// Draws part of a building: the lowest rows are floors, the rest is roof.
    fn draw_building(&self, map: &Map, column: usize, row: usize) {
        let Some(facade) = facade_of(map[row][column]) else {
            return;
        };
        let look = look(facade);
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        // Only cells of the same kind join, so neighbors keep their own edges.
        let same = |other: Tile| facade_of(other) == Some(facade);
        let sides = Sides::find(map, column, row, same);
        let below = (row + 1..MAP_ROWS)
            .take_while(|&r| same(map[r][column]))
            .count();

        if below >= look.floors {
            let [top, bottom, single] = look.roof;
            let is_lowest = below == look.floors;
            let base = match (sides.above, is_lowest) {
                (false, true) => single,
                (false, false) => top,
                (true, true) => bottom,
                (true, false) => top + SHEET_COLUMNS, // Middle of a very deep roof.
            };
            self.draw(base + sides.horizontal(), x, y);
            if look.vent && is_lowest && column.is_multiple_of(3) {
                self.draw(ROOF_VENT, x, y);
            }
            return;
        }

        let [top, middle, ground] = look.wall;
        let is_ground = below == 0;
        let wall = if is_ground {
            ground
        } else if below + 1 == look.floors {
            top
        } else {
            middle
        };
        self.draw(wall + sides.horizontal(), x, y);

        if matches!(map[row][column], Tile::Door(_)) {
            self.draw(look.door, x, y);
        } else if is_ground {
            match look.window {
                Window::One(index) => self.draw(index, x, y),
                Window::Shop => self.draw(SHOP_WINDOW + sides.horizontal(), x, y),
            }
        } else {
            self.draw(look.upper_window, x, y);
        }
        if is_ground && look.awning {
            self.draw(AWNING + sides.horizontal(), x, y - 5.0);
        }
    }

    /// Draws the player. `position` is in tiles and may be fractional mid-step.
    /// `frame` is 0 when standing, 1 or 2 while walking.
    fn draw_player(&self, facing: Direction, position: (f32, f32), frame: usize) {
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

    /// Draws the player inside their car.
    fn draw_car(&self, facing: Direction, position: (f32, f32)) {
        let x = (position.0 * TILE_SIZE).round();
        let y = (position.1 * TILE_SIZE).round();
        match facing {
            Direction::Down => self.draw_tall(CAR_FRONT, x, y),
            Direction::Up => self.draw_tall(CAR_BACK, x, y),
            Direction::Left | Direction::Right => {
                // Centered on the tile. The art looks to the left.
                let flip = facing == Direction::Right;
                for half in 0..2 {
                    let column = if flip { 1 - half } else { half };
                    let left = x - TILE_SIZE / 2.0 + column as f32 * TILE_SIZE;
                    self.draw_flipped(CAR_SIDE + half - SHEET_COLUMNS, left, y - TILE_SIZE, flip);
                    self.draw_flipped(CAR_SIDE + half, left, y, flip);
                }
            }
        }
    }

    /// Like `draw`, optionally mirrored.
    fn draw_flipped(&self, index: usize, x: f32, y: f32, flip_x: bool) {
        let column = (index % SHEET_COLUMNS) as f32;
        let row = (index / SHEET_COLUMNS) as f32;
        let source = Rect::new(column * TILE_SIZE, row * TILE_SIZE, TILE_SIZE, TILE_SIZE);
        draw_texture_ex(
            &self.texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                source: Some(source),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Draws a character standing on the given tile, looking down.
    fn draw_person(&self, sprite: usize, (column, row): (usize, usize)) {
        let x = column as f32 * TILE_SIZE;
        let y = row as f32 * TILE_SIZE;
        self.draw(sprite, x, y);
    }

    /// Draws the whole encounter screen.
    pub fn draw_encounter(&self, fight: &Encounter) {
        draw_rectangle(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT, ENCOUNTER_BACKGROUND);

        // The clerk, behind a counter.
        self.draw_scaled(CLERK, 168.0, 16.0, 3.0);
        draw_rectangle(152.0, 55.0, 80.0, 9.0, COUNTER);
        // The player, seen from behind.
        self.draw_scaled(PLAYER_UP, 24.0, 48.0, 3.0);

        draw_bar(text::PAPERWORK, fight.paperwork, MAX_PAPERWORK, 8.0, 8.0);
        draw_bar(text::PATIENCE, fight.patience, MAX_PATIENCE, 128.0, 68.0);

        ui::frame(2.0, 96.0, GAME_WIDTH - 4.0, GAME_HEIGHT - 97.0);
        match fight.phase {
            Phase::Choosing => {
                for (index, action) in Action::ALL.iter().enumerate() {
                    let baseline = 108.0 + index as f32 * 11.0;
                    if index == fight.cursor {
                        draw_rectangle(12.0, baseline - 6.0, 4.0, 4.0, ui::INK);
                    }
                    let color = if fight.is_available(*action) {
                        ui::INK
                    } else {
                        GRAY
                    };
                    ui::write(action.label(), 22.0, baseline, color);
                }
            }
            Phase::Report { player, clerk } => {
                let lines = player.lines().chain(clerk.into_iter().flat_map(str::lines));
                for (index, line) in lines.enumerate() {
                    ui::write(line, 12.0, 112.0 + index as f32 * 11.0, ui::INK);
                }
            }
        }
    }
}

/// How many pixels higher the rider sits than someone standing.
const BIKE_SEAT_HEIGHT: f32 = 6.0;
/// How many pixels below its tile the bike is drawn, so it does not hide the face.
const BIKE_DROP: f32 = 3.0;
const MOTO_FRAME_WIDTH: f32 = 24.0;

/// The bike and the motorbike. Each sheet has four frames in a row, facing down,
/// up, left and right.
pub struct WheelSheets {
    bike: Texture2D,
    moto: Texture2D,
}

impl WheelSheets {
    pub fn load() -> Self {
        let load = |bytes: &[u8]| {
            let texture = Texture2D::from_file_with_format(bytes, None);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        WheelSheets {
            bike: load(include_bytes!("../assets/bicycle/bike.png")),
            moto: load(include_bytes!("../assets/bike/moto.png")),
        }
    }

    /// `position` is in tiles. Cars come from the tile sheet, not from here.
    fn draw(&self, vehicle: Vehicle, facing: Direction, position: (f32, f32)) {
        let (texture, width) = match vehicle {
            Vehicle::Bike => (&self.bike, TILE_SIZE),
            Vehicle::Moto => (&self.moto, MOTO_FRAME_WIDTH),
            Vehicle::Car => return,
        };
        let frame = match facing {
            Direction::Down => 0.0,
            Direction::Up => 1.0,
            Direction::Left => 2.0,
            Direction::Right => 3.0,
        };
        draw_texture_ex(
            texture,
            // Centered on the tile, even when wider than it.
            (position.0 * TILE_SIZE - (width - TILE_SIZE) / 2.0).round(),
            (position.1 * TILE_SIZE).round() + BIKE_DROP,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(frame * width, 0.0, width, TILE_SIZE)),
                ..Default::default()
            },
        );
    }
}

/// Rows of the dog sheets, which hold 16x16 frames.
const DOG_RUNNING_ROW: usize = 1;
const DOG_RUNNING_FRAMES: usize = 6;
const DOG_SITTING_ROW: usize = 2;
const DOG_SITTING_FRAMES: usize = 4;
const DOG_RUNNING_FRAMES_PER_SECOND: f64 = 12.0;
const DOG_SITTING_FRAMES_PER_SECOND: f64 = 6.0;

/// The dogs. Each color has its own sheet, in the order the walk picks them up.
pub struct DogSheet {
    colors: [Texture2D; 3],
}

impl DogSheet {
    pub fn load() -> Self {
        let load = |bytes: &[u8]| {
            let texture = Texture2D::from_file_with_format(bytes, None);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        DogSheet {
            colors: [
                load(include_bytes!("../assets/dog/spritesheet_brown.png")),
                load(include_bytes!("../assets/dog/spritesheet_black.png")),
                load(include_bytes!("../assets/dog/spritesheet_white.png")),
            ],
        }
    }

    fn draw_follower(&self, follower: &Follower, time: f64) {
        if follower.moving {
            let frame = (time * DOG_RUNNING_FRAMES_PER_SECOND) as usize % DOG_RUNNING_FRAMES;
            let cell = (frame, DOG_RUNNING_ROW);
            self.draw_frame(follower.dog, cell, follower.position, follower.facing_left);
        } else {
            self.draw_sitting(follower.dog, follower.position, follower.facing_left, time);
        }
    }

    /// A dog sitting and wagging its tail. `position` is in tiles.
    fn draw_sitting(&self, dog: usize, position: (f32, f32), facing_left: bool, time: f64) {
        let frame = (time * DOG_SITTING_FRAMES_PER_SECOND) as usize % DOG_SITTING_FRAMES;
        self.draw_frame(dog, (frame, DOG_SITTING_ROW), position, facing_left);
    }

    /// Draws the frame at `(column, row)` of a sheet. The art looks to the right.
    fn draw_frame(
        &self,
        dog: usize,
        (column, row): (usize, usize),
        position: (f32, f32),
        facing_left: bool,
    ) {
        let source = Rect::new(
            column as f32 * TILE_SIZE,
            row as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        );
        draw_texture_ex(
            &self.colors[dog % self.colors.len()],
            (position.0 * TILE_SIZE).round(),
            (position.1 * TILE_SIZE).round(),
            WHITE,
            DrawTextureParams {
                source: Some(source),
                flip_x: facing_left,
                ..Default::default()
            },
        );
    }
}

/// A titled meter, such as the player's patience.
fn draw_bar(title: &str, value: u32, max: u32, x: f32, y: f32) {
    const WIDTH: f32 = 104.0;
    ui::frame(x, y, WIDTH, 26.0);
    ui::write(&format!("{title} {value}"), x + 7.0, y + 12.0, ui::INK);
    let full = WIDTH - 14.0;
    draw_rectangle(x + 7.0, y + 16.0, full, 5.0, ui::INK);
    let filled = (full * value as f32 / max as f32).round();
    draw_rectangle(x + 7.0, y + 16.0, filled, 5.0, METER);
}

/// A camera that draws onto `canvas` the part of the world around `position` (in tiles).
pub fn world_camera(canvas: &RenderTarget, position: (f32, f32)) -> Camera2D {
    let focus_x = (position.0 + 0.5) * TILE_SIZE;
    let focus_y = (position.1 + 0.5) * TILE_SIZE;
    screen_camera(
        canvas,
        camera_start(focus_x, GAME_WIDTH, MAP_COLS as f32 * TILE_SIZE),
        camera_start(focus_y, GAME_HEIGHT, MAP_ROWS as f32 * TILE_SIZE),
    )
}

/// A camera onto `canvas` whose top-left corner is at (x, y).
/// Use (0, 0) for things fixed on screen, such as menus.
pub fn screen_camera(canvas: &RenderTarget, x: f32, y: f32) -> Camera2D {
    let mut camera = Camera2D::from_display_rect(Rect::new(x, y, GAME_WIDTH, GAME_HEIGHT));
    camera.render_target = Some(canvas.clone());
    camera
}

/// Writes the name of each place on top of its building.
fn draw_signs(map: &Map) {
    for (row, tiles) in map.iter().enumerate() {
        for (column, tile) in tiles.iter().enumerate() {
            let Tile::Door(place) = tile else {
                continue;
            };
            let roof_row = (0..row)
                .rev()
                .take_while(|&r| facade_of(map[r][column]) == Some(place.facade()))
                .last()
                .unwrap_or(row);
            let name = text::sign(*place);
            let width = ui::text_width(name) + 6.0;
            let x = ((column as f32 + 0.5) * TILE_SIZE - width / 2.0).round();
            let y = roof_row as f32 * TILE_SIZE + 1.0;
            ui::tag(name, x, y);
        }
    }
}

/// The kind of building that covers a cell, if any.
fn facade_of(tile: Tile) -> Option<Facade> {
    match tile {
        Tile::Wall(facade) => Some(facade),
        Tile::Door(place) => Some(place.facade()),
        _ => None,
    }
}

/// Whether vehicles use this cell. Sidewalks get a curb next to it.
fn is_road(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Street
            | Tile::Lane
            | Tile::Crosswalk
            | Tile::VerticalLane
            | Tile::VerticalCrosswalk
            | Tile::Prop(Prop::YellowCar | Prop::RedCar)
    )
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

/// Draws the virtual screen onto the window, centered and scaled by a whole number
/// so every game pixel has the same size. The unused area stays black.
/// `side` is the room kept free on the left and on the right.
pub fn draw_to_window(screen: &Texture2D, side: f32) {
    let canvas = vec2(GAME_WIDTH, GAME_HEIGHT) * CANVAS_SCALE;
    let fit = f32::min(
        (screen_width() - side * 2.0) / canvas.x,
        screen_height() / canvas.y,
    );
    // A window smaller than the canvas shrinks it instead of cutting it.
    let scale = if fit < 1.0 { fit } else { fit.floor() };
    let size = canvas * scale;
    let x = ((screen_width() - size.x) / 2.0).floor();
    let y = ((screen_height() - size.y) / 2.0).floor();

    // Skipping whole pixels would break the letters, so blend them when shrinking.
    screen.set_filter(if scale < 1.0 {
        FilterMode::Linear
    } else {
        FilterMode::Nearest
    });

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
