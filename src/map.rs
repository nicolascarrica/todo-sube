use crate::tile::Tile;

/// Map size in tiles.
pub const MAP_COLS: usize = 10;
pub const MAP_ROWS: usize = 9;

/// A grid of tiles, indexed as `map[row][column]`.
pub type Map = [[Tile; MAP_COLS]; MAP_ROWS];

/// The starting neighborhood. Hardcoded until we have real maps.
pub fn neighborhood() -> Map {
    use Tile::*;

    // Kept as a visual grid, so no auto-format.
    #[rustfmt::skip]
    let map = [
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
    map
}
