use crate::tile::{Facade, Place, Prop, Tile};

/// Map size in tiles.
pub const MAP_COLS: usize = 46;
/// The first column of the part of town that is closed at the start.
const CLOSED_FROM: usize = 27;
pub const MAP_ROWS: usize = 24;

/// A grid of tiles, indexed as `map[row][column]`.
pub type Map = [[Tile; MAP_COLS]; MAP_ROWS];

/// The town, one character per tile. Edit it and run the game!
///
/// `.` sidewalk   `g` grass      `w` water       `T` tree
/// `=` street     `-` lane line  `:` lane line going up and down
/// `z` crosswalk  `Z` crosswalk over a street going up and down
/// walls: `1` house  `2` kiosk  `3` office  `4` bank  `5` apartments
///        `6` pizzeria  `7` vet  `8` chalet
///        `9` vehicle agency  `0` betting shop  `R` real estate office  `S` supermarket
///        `F` PH  `D` duplex  `G` cottage
/// doors: `H` home  `K` kiosk  `V` paperwork window  `B` bank
///        `E` apartment building  `P` pizzeria  `Q` vet  `C` chalet  `A` agency  `L` betting shop
///        `I` real estate office  `M` supermarket
///        `J` PH  `N` duplex  `O` cottage
/// `l` lamp  `b` bench  `t` bin  `s` bus stop  `c` yellow car  `r` red car
/// `i` traffic light  `m` mailbox  `h` hydrant  `x` crate  `f` fence
/// `p` `q` people
const TOWN: [&str; MAP_ROWS] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTT....T.=:=.T.T.333333.=:=.T..T..=:=.T.T....T",
    "TT.....T.=:=....T333333.=:=.......=:=.....000T",
    "T.1111...=:=.222.333333.=:=.66666.=:=.7777000T",
    "T.11H1m.t=:=.2K2h33V333.=:=.66P66x=:=t7Q770L0T",
    "Tb.......ZZZ..........q.ZZZ.......ZZZ........T",
    "T=======z===z==========z===z=====z===z=======T",
    "T-------z===z----------z===z-----z===z-------T",
    "T==r====z===z====c=====z===z==c==z===z===r===T",
    "T..l...i.ZZZ.s....l...i.ZZZ.i...l.ZZZ.i....l.T",
    "T...ggggg=:=444444.55555=:=..T.T..=:=.gggggggT",
    "T999ggggg=:=444444.55555=:=.88888.=:=.gggggggT",
    "T999gwwwg=:=444444.55555=:=.88888.=:=.ggwwwggT",
    "T9A9gwwwg=:=44B444.55E55=:=.88C88.=:=.ggwwwggT",
    "TT..ggggg=:=......t.....=:=......q=:=.gggggggT",
    "T.b.ggggg=:=xx.....T...m=:=.ff.ff.=:=.gggggggT",
    "T........ZZZ............ZZZ.......ZZZ...b....T",
    "T=======z======c=======z=======r=====z=======T",
    "T..T.....=:=...l........=:=...T...=:=.....l..T",
    "TTRRRRRR.=:=.SSSSSSS....=:=..FFF..=:=DDD.GGG.T",
    "TTRRRRRR.=:=.SSSSSSS.T..=:=..FFF..=:=DDD.GGG.T",
    "TTRRIRRR.=:=.SSSMSSS..T.=:=..FJF..=:=DNDTGOG.T",
    "T.b......=:=.......t.x..=:=.....b.=:=......b.T",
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
        'Z' => Tile::VerticalCrosswalk,
        ':' => Tile::VerticalLane,
        'g' => Tile::Grass,
        'w' => Tile::Water,
        'T' => Tile::Tree,
        '1' => Tile::Wall(Facade::House),
        '2' => Tile::Wall(Facade::Kiosk),
        '3' => Tile::Wall(Facade::Office),
        '4' => Tile::Wall(Facade::Bank),
        '5' => Tile::Wall(Facade::Apartments),
        '6' => Tile::Wall(Facade::Pizzeria),
        '7' => Tile::Wall(Facade::Vet),
        '8' => Tile::Wall(Facade::Chalet),
        '9' => Tile::Wall(Facade::Agency),
        '0' => Tile::Wall(Facade::Quiniela),
        'R' => Tile::Wall(Facade::Realty),
        'S' => Tile::Wall(Facade::Market),
        'F' => Tile::Wall(Facade::Ph),
        'D' => Tile::Wall(Facade::Duplex),
        'G' => Tile::Wall(Facade::Cottage),
        'H' => Tile::Door(Place::Home),
        'A' => Tile::Door(Place::Agency),
        'L' => Tile::Door(Place::Quiniela),
        'I' => Tile::Door(Place::Realty),
        'M' => Tile::Door(Place::Market),
        'J' => Tile::Door(Place::Ph),
        'N' => Tile::Door(Place::Duplex),
        'O' => Tile::Door(Place::Cottage),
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
        'i' => Tile::Prop(Prop::TrafficLight),
        'm' => Tile::Prop(Prop::Mailbox),
        'h' => Tile::Prop(Prop::Hydrant),
        'x' => Tile::Prop(Prop::Crate),
        'f' => Tile::Prop(Prop::Fence),
        'p' => Tile::Prop(Prop::Woman),
        'q' => Tile::Prop(Prop::Worker),
        other => panic!("unknown map symbol: {other}"),
    }
}

/// A small fixed layout for tests, so editing the town does not break them.
#[cfg(test)]
pub fn test_map() -> Map {
    let mut map = [[Tile::Sidewalk; MAP_COLS]; MAP_ROWS];
    map[3][3] = Tile::Wall(Facade::Office);
    map[4][2] = Tile::Wall(Facade::Office);
    map[4][3] = Tile::Door(Place::PaperworkWindow);
    map[6][6] = Tile::Water;
    map[5][0] = Tile::Tree;
    map
}

/// Fails unless every door, dog hideout, stranger spot and the neighbor can be
/// reached by walking from the start.
#[cfg(test)]
pub fn assert_everything_reachable(map: &Map) {
    let mut seen = [[false; MAP_COLS]; MAP_ROWS];
    let mut pending = vec![crate::game::START];
    while let Some((column, row)) = pending.pop() {
        let blocked = !map[row][column].is_walkable() || (column, row) == crate::game::NEIGHBOR;
        if seen[row][column] || blocked {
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
    for (column, row) in crate::dogs::HIDEOUTS
        .into_iter()
        .chain(crate::street::SPOTS)
    {
        assert!(seen[row][column], "cannot reach {column},{row}");
    }
    let (column, row) = crate::game::NEIGHBOR;
    assert!(map[row][column].is_walkable());
    assert!(seen[row][column - 1] || seen[row][column + 1]);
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

    #[test]
    fn all_doors_and_the_neighbor_are_reachable() {
        assert_everything_reachable(&town());
    }

    #[test]
    fn the_changer_stands_on_free_sidewalk() {
        let (column, row) = crate::game::CHANGER;
        assert_eq!(town()[row][column], Tile::Sidewalk);
        assert_eq!(town()[row][column - 1], Tile::Sidewalk);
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
