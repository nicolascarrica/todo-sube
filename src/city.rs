//! What changes in town from one day to the next: parked cars and people.
//! Pure game logic: no rendering or input code lives here.

use crate::map::Map;
use crate::tile::{Prop, Tile};

/// Places on the street where a car may be parked.
const PARKING: [(usize, usize); 11] = [
    (3, 8),
    (14, 8),
    (19, 8),
    (30, 8),
    (32, 8),
    (41, 8),
    (5, 17),
    (15, 17),
    (20, 17),
    (31, 17),
    (41, 17),
];
/// Out-of-the-way places where somebody may be hanging around.
const HANGOUTS: [(usize, usize); 10] = [
    (22, 5),
    (1, 9),
    (17, 14),
    (14, 1),
    (5, 2),
    (17, 22),
    (6, 18),
    (29, 16),
    (40, 2),
    (38, 22),
];
const CARS: [Prop; 5] = [
    Prop::YellowCar,
    Prop::RedCar,
    Prop::GreenCar,
    Prop::YellowVan,
    Prop::RedVan,
];
const PEOPLE: [Prop; 3] = [Prop::Woman, Prop::Worker, Prop::Builder];

/// Replaces the cars and people of `map` with the ones out on `day`. Only free
/// street and sidewalk get filled, so closed parts of town stay as they are.
pub fn dress(map: &mut Map, day: u32) {
    let day = day as usize;
    for (index, &(column, row)) in PARKING.iter().enumerate() {
        let out = (day * 5 + index * 7) % 11 < 5;
        let car = CARS[(day + index) % CARS.len()];
        place(&mut map[row][column], Tile::Street, out.then_some(car));
    }
    for (index, &(column, row)) in HANGOUTS.iter().enumerate() {
        let out = (day * 3 + index * 7) % 10 < 4;
        let person = PEOPLE[(day + index) % PEOPLE.len()];
        place(&mut map[row][column], Tile::Sidewalk, out.then_some(person));
    }
}

/// Empties the tile of yesterday's car or person, then puts `today` there.
fn place(tile: &mut Tile, ground: Tile, today: Option<Prop>) {
    if matches!(tile, Tile::Prop(prop) if CARS.contains(prop) || PEOPLE.contains(prop)) {
        *tile = ground;
    }
    if let Some(prop) = today {
        if *tile == ground {
            *tile = Tile::Prop(prop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{neighborhood, town};

    #[test]
    fn every_slot_is_free_street_or_sidewalk() {
        let mut bare = town();
        for (slots, ground) in [
            (&PARKING[..], Tile::Street),
            (&HANGOUTS[..], Tile::Sidewalk),
        ] {
            for &(column, row) in slots {
                place(&mut bare[row][column], ground, None);
                assert_eq!(bare[row][column], ground, "{column},{row}");
            }
        }
    }

    #[test]
    fn the_town_looks_different_the_next_day() {
        for day in 1..30 {
            let (mut today, mut tomorrow) = (town(), town());
            dress(&mut today, day);
            dress(&mut tomorrow, day + 1);
            assert!(today != tomorrow, "day {day}");
        }
    }

    #[test]
    fn nobody_ever_blocks_a_door_or_a_dog() {
        // The pattern repeats well before this many days.
        for day in 1..=120 {
            let mut map = town();
            dress(&mut map, day);
            crate::map::assert_everything_reachable(&map);
        }
    }

    #[test]
    fn the_closed_part_of_town_stays_hidden() {
        let mut map = neighborhood();
        dress(&mut map, 3);
        assert!(map[8][30] == Tile::Tree);
    }
}
