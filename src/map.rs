use crate::tile::{Facade, Place, Prop, Tile};

/// Map size in tiles.
pub const MAP_COLS: usize = 30;
pub const MAP_ROWS: usize = 20;

/// A grid of tiles, indexed as `map[row][column]`.
pub type Map = [[Tile; MAP_COLS]; MAP_ROWS];

/// The neighborhood, one character per tile. Edit it and run the game!
///
/// `.` sidewalk   `=` street      `-` lane line   `z` crosswalk
/// `g` grass      `w` water       `T` tree
/// `#` orange wall               `%` red wall
/// doors: `H` home  `K` kiosk  `V` paperwork window  `B` bank
///        `E` apartment building
/// `l` lamp  `b` bench  `t` bin  `s` bus stop  `c` yellow car  `r` red car
const NEIGHBORHOOD: [&str; MAP_ROWS] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TT.......TT........T........TT",
    "T..#####....%%%%%....#######.T",
    "T..#####....%%%%%....#######.T",
    "T..##H##.b..%%K%%..t.###V###.T",
    "T............................T",
    "T=========zz=====c======zz===T",
    "T---------zz------------zz---T",
    "T====r====zz=======c====zz===T",
    "T..l....l....s.l......l....l.T",
    "T............................T",
    "T.Tggg.b.gggT..%%%%%..#####..T",
    "T..gggwwwggg...%%%%%..#####..T",
    "T.TgggwwwgggTt.%%B%%..##E##..T",
    "T..gggwwwggg.........l.....t.T",
    "T.Tggg.b.gggT.......TT.....TTT",
    "T............................T",
    "T===r========zz=======c======T",
    "T............................T",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

/// The starting neighborhood.
pub fn neighborhood() -> Map {
    parse(&NEIGHBORHOOD)
}

/// Turns the text drawing into tiles. Panics on a bad drawing: it is a programming error.
fn parse(rows: &[&str; MAP_ROWS]) -> Map {
    let mut map = [[Tile::Sidewalk; MAP_COLS]; MAP_ROWS];
    for (row, line) in rows.iter().enumerate() {
        assert_eq!(
            line.chars().count(),
            MAP_COLS,
            "bad length in map row {row}"
        );
        for (column, symbol) in line.chars().enumerate() {
            map[row][column] = tile_for(symbol);
        }
    }
    map
}

fn tile_for(symbol: char) -> Tile {
    match symbol {
        '.' => Tile::Sidewalk,
        '=' => Tile::Street,
        '-' => Tile::Lane,
        'z' => Tile::Crosswalk,
        'g' => Tile::Grass,
        'w' => Tile::Water,
        'T' => Tile::Tree,
        '#' => Tile::Wall(Facade::Orange),
        '%' => Tile::Wall(Facade::Red),
        'H' => Tile::Door(Place::Home),
        'K' => Tile::Door(Place::Kiosk),
        'V' => Tile::Door(Place::PaperworkWindow),
        'B' => Tile::Door(Place::Bank),
        'E' => Tile::Door(Place::Building),
        'l' => Tile::Prop(Prop::Lamp),
        'b' => Tile::Prop(Prop::Bench),
        't' => Tile::Prop(Prop::Bin),
        's' => Tile::Prop(Prop::BusStop),
        'c' => Tile::Prop(Prop::YellowCar),
        'r' => Tile::Prop(Prop::RedCar),
        other => panic!("unknown map symbol: {other}"),
    }
}

/// A small fixed layout for tests, so editing the town does not break them.
#[cfg(test)]
pub fn test_map() -> Map {
    let mut map = [[Tile::Sidewalk; MAP_COLS]; MAP_ROWS];
    map[3][3] = Tile::Wall(Facade::Orange);
    map[4][2] = Tile::Wall(Facade::Orange);
    map[4][3] = Tile::Door(Place::PaperworkWindow);
    map[6][6] = Tile::Water;
    map[5][0] = Tile::Tree;
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every door must be reachable by walking from the start.
    #[test]
    fn all_doors_and_the_neighbor_are_reachable() {
        let map = neighborhood();
        let mut seen = [[false; MAP_COLS]; MAP_ROWS];
        let mut pending = vec![crate::game::START];
        while let Some((column, row)) = pending.pop() {
            if seen[row][column] || !map[row][column].is_walkable() {
                continue;
            }
            if (column, row) == crate::game::NEIGHBOR {
                continue;
            }
            seen[row][column] = true;
            // The border is all trees, so these never leave the map.
            pending.extend([
                (column - 1, row),
                (column + 1, row),
                (column, row - 1),
                (column, row + 1),
            ]);
        }

        for (row, tiles) in map.iter().enumerate() {
            for (column, tile) in tiles.iter().enumerate() {
                if let Tile::Door(place) = tile {
                    assert!(seen[row][column], "cannot reach {place:?}");
                }
            }
        }
        let (column, row) = crate::game::NEIGHBOR;
        assert!(map[row][column].is_walkable());
        assert!(seen[row][column - 1] || seen[row][column + 1]);
    }

    #[test]
    fn the_town_is_surrounded_by_trees() {
        let map = neighborhood();
        assert!(map[0]
            .iter()
            .chain(&map[MAP_ROWS - 1])
            .all(|t| *t == Tile::Tree));
        assert!(map
            .iter()
            .all(|r| r[0] == Tile::Tree && r[MAP_COLS - 1] == Tile::Tree));
    }
}
