use crate::tile::{Facade, Place, Prop, Tile};

/// Map size in tiles.
pub const MAP_COLS: usize = 46;
/// The first column of the part of town that is closed at the start.
const CLOSED_FROM: usize = 29;
pub const MAP_ROWS: usize = 20;

/// A grid of tiles, indexed as `map[row][column]`.
pub type Map = [[Tile; MAP_COLS]; MAP_ROWS];

/// The town, one character per tile. Edit it and run the game!
///
/// `.` sidewalk   `=` street      `-` lane line   `z` crosswalk
/// `g` grass      `w` water       `T` tree
/// `#` orange wall               `%` red wall
/// doors: `H` home  `K` kiosk  `V` paperwork window  `B` bank
///        `E` apartment building  `P` pizzeria  `Q` vet  `C` chalet
/// `l` lamp  `b` bench  `t` bin  `s` bus stop  `c` yellow car  `r` red car
const TOWN: [&str; MAP_ROWS] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TT.......TT........T........T...T........T...T",
    "T..#####....%%%%%....#######...%%%%%..#####..T",
    "T..#####....%%%%%....#######...%%%%%..#####..T",
    "T..##H##.b..%%K%%..t.###V###...%%P%%..##Q##..T",
    "T............................................T",
    "T=========zz=====c======zz=============zz====T",
    "T---------zz------------zz-------------zz----T",
    "T====r====zz=======c====zz=======c=====zz====T",
    "T..l....l....s.l......l....l.....l....s....l.T",
    "T............................................T",
    "T.Tggg.b.gggT..%%%%%..#####....#####..gggggg.T",
    "T..gggwwwggg...%%%%%..#####....#####..ggwwgg.T",
    "T.TgggwwwgggTt.%%B%%..##E##....##C##..ggwwgg.T",
    "T..gggwwwggg.........l.....t..........gggggg.T",
    "T.Tggg.b.gggT.......TT.....TT..b..T....b.....T",
    "T............................................T",
    "T===r========zz=======c============c===zz====T",
    "T............................................T",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

/// The whole town.
pub fn town() -> Map {
    parse(&TOWN)
}

/// The town at the start of the game: the east side is still hidden by trees.
pub fn neighborhood() -> Map {
    let mut map = town();
    for row in &mut map {
        row[CLOSED_FROM..].fill(Tile::Tree);
    }
    map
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
        'P' => Tile::Door(Place::Pizzeria),
        'Q' => Tile::Door(Place::Vet),
        'C' => Tile::Door(Place::Chalet),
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

/// The fewest steps from the door of `from` to the door of `to`.
#[cfg(test)]
pub fn steps_between(map: &Map, from: Place, to: Place) -> u32 {
    let door = |place| {
        (0..MAP_ROWS)
            .flat_map(|row| (0..MAP_COLS).map(move |column| (column, row)))
            .find(|&(column, row)| map[row][column] == Tile::Door(place))
            .expect("the town has every door")
    };
    let goal = door(to);
    let mut seen = [[false; MAP_COLS]; MAP_ROWS];
    let mut pending = std::collections::VecDeque::from([(door(from), 0)]);
    while let Some(((column, row), steps)) = pending.pop_front() {
        let blocked = !map[row][column].is_walkable() || (column, row) == crate::game::NEIGHBOR;
        if seen[row][column] || blocked {
            continue;
        }
        if (column, row) == goal {
            return steps;
        }
        seen[row][column] = true;
        // The border is all trees, so these never leave the map.
        for next in [
            (column - 1, row),
            (column + 1, row),
            (column, row - 1),
            (column, row + 1),
        ] {
            pending.push_back((next, steps + 1));
        }
    }
    panic!("no way from {from:?} to {to:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every door must be reachable by walking from the start.
    #[test]
    fn all_doors_and_the_neighbor_are_reachable() {
        let map = town();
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
    fn the_new_doors_are_hidden_at_the_start() {
        let closed = neighborhood();
        assert!(!closed
            .iter()
            .flatten()
            .any(|tile| *tile == Tile::Door(Place::Pizzeria)));
    }

    #[test]
    fn the_town_is_surrounded_by_trees() {
        let map = town();
        assert!(map[0]
            .iter()
            .chain(&map[MAP_ROWS - 1])
            .all(|t| *t == Tile::Tree));
        assert!(map
            .iter()
            .all(|r| r[0] == Tile::Tree && r[MAP_COLS - 1] == Tile::Tree));
    }
}
