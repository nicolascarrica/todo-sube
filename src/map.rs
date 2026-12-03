use crate::tile::Tile;

/// Map size in tiles.
pub const MAP_COLS: usize = 15;
pub const MAP_ROWS: usize = 10;

/// A grid of tiles, indexed as `map[row][column]`.
pub type Map = [[Tile; MAP_COLS]; MAP_ROWS];

/// The starting neighborhood. Hardcoded until we have real maps.
pub fn neighborhood() -> Map {
    use Tile::*;

    // Kept as a visual grid, so no auto-format.
    #[rustfmt::skip]
    let map = [
        [Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree],
        [Tree,     Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Tree],
        [Tree,     Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Grass,    Grass,    Sidewalk, Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Tree],
        [Tree,     Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Grass,    Grass,    Sidewalk, Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Tree],
        [Tree,     Sidewalk, Wall,     Door,     Wall,     Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Wall,     Wall,     Wall,     Sidewalk, Tree],
        [Tree,     Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Street,   Tree],
        [Tree,     Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Water,    Water,    Sidewalk, Sidewalk, Grass,    Grass,    Grass,    Sidewalk, Tree],
        [Tree,     Grass,    Grass,    Grass,    Sidewalk, Sidewalk, Water,    Water,    Sidewalk, Sidewalk, Grass,    Grass,    Grass,    Sidewalk, Tree],
        [Tree,     Grass,    Grass,    Grass,    Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Sidewalk, Tree],
        [Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree,     Tree],
    ];
    map
}
