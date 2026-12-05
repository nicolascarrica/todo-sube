use crate::tile::Place;

/// The homes with a dog. Each walk takes care of three of them.
const HOMES: [Place; 5] = [
    Place::Chalet,
    Place::Building,
    Place::Ph,
    Place::Duplex,
    Place::Cottage,
];
/// How many dogs go on one walk.
const DOGS: usize = 3;

/// Where a runaway dog can end up sitting, as (column, row). Each walk uses the next one.
pub const HIDEOUTS: [(usize, usize); 6] =
    [(4, 14), (43, 14), (22, 15), (14, 22), (30, 1), (44, 22)];

/// One walk: pick up every dog, and fetch the one that runs away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DogWalk {
    /// Whether the dog of each owner has been picked up.
    picked: [bool; DOGS],
    /// Where the runaway dog is sitting, while it is loose.
    pub loose: Option<(usize, usize)>,
    /// Which dog is the one that runs away: the first one picked up.
    runaway: usize,
    /// How many walks came before this one.
    number: usize,
}

impl DogWalk {
    pub fn new(number: usize) -> Self {
        DogWalk {
            picked: [false; DOGS],
            loose: None,
            runaway: 0,
            number,
        }
    }

    /// The doors where the dogs of this walk wait. They change from walk to walk.
    pub fn owners(self) -> [Place; DOGS] {
        let first = self.number * 2;
        std::array::from_fn(|dog| HOMES[(first + dog) % HOMES.len()])
    }

    /// Picks up the dog living at `place`, if there is one waiting.
    /// With the second dog on the leash, one of them runs away.
    pub fn pick_up(&mut self, place: Place) -> bool {
        let Some(index) = self.owners().iter().position(|owner| *owner == place) else {
            return false;
        };
        if self.picked[index] {
            return false;
        }
        let first = self.picked.iter().position(|picked| *picked);
        self.picked[index] = true;
        if self.picked.iter().filter(|picked| **picked).count() == 2 {
            self.runaway = first.unwrap_or(index);
            self.loose = Some(HIDEOUTS[self.number % HIDEOUTS.len()]);
        }
        true
    }

    /// Grabs the runaway dog if it is sitting at `position`.
    pub fn catch(&mut self, position: (usize, usize)) -> bool {
        if self.loose != Some(position) {
            return false;
        }
        self.loose = None;
        true
    }

    /// The dogs walking with the player, numbered from 0 within this walk.
    pub fn leashed(&self) -> impl Iterator<Item = usize> + '_ {
        (0..DOGS).filter(|&dog| self.picked[dog] && Some(dog) != self.loose_dog())
    }

    /// Which dog is running free, if any.
    pub fn loose_dog(&self) -> Option<usize> {
        self.loose.map(|_| self.runaway)
    }

    /// The next door to visit, if any dog is still waiting.
    pub fn next_owner(&self) -> Option<Place> {
        self.owners()
            .into_iter()
            .zip(self.picked)
            .find(|(_, picked)| !picked)
            .map(|(owner, _)| owner)
    }

    /// Every dog is on the leash.
    pub fn is_complete(&self) -> bool {
        self.next_owner().is_none() && self.loose.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::town;

    #[test]
    fn the_second_dog_makes_one_run_away() {
        let mut walk = DogWalk::new(0);
        assert!(walk.pick_up(walk.owners()[0]));
        assert_eq!(walk.loose, None);
        assert!(walk.pick_up(walk.owners()[1]));
        assert_eq!(walk.loose, Some(HIDEOUTS[0]));
    }

    #[test]
    fn the_runaway_leaves_the_leash_until_caught() {
        let mut walk = DogWalk::new(0);
        walk.pick_up(walk.owners()[2]);
        assert_eq!(walk.leashed().collect::<Vec<_>>(), [2]);
        walk.pick_up(walk.owners()[0]);
        assert_eq!(walk.loose_dog(), Some(2));
        assert_eq!(walk.leashed().collect::<Vec<_>>(), [0]);
        walk.catch(HIDEOUTS[0]);
        assert_eq!(walk.leashed().collect::<Vec<_>>(), [0, 2]);
    }

    #[test]
    fn the_walk_needs_the_runaway_back() {
        let mut walk = DogWalk::new(1);
        for owner in walk.owners() {
            walk.pick_up(owner);
        }
        assert!(!walk.is_complete());
        assert!(!walk.catch((0, 0)));
        assert!(walk.catch(HIDEOUTS[1]));
        assert!(walk.is_complete());
    }

    #[test]
    fn each_dog_is_picked_up_once() {
        let mut walk = DogWalk::new(0);
        assert!(walk.pick_up(walk.owners()[0]));
        assert!(!walk.pick_up(walk.owners()[0]));
        assert!(!walk.pick_up(Place::Kiosk));
    }

    #[test]
    fn the_next_walk_goes_to_other_homes() {
        for number in 0..10 {
            let today = DogWalk::new(number).owners();
            assert_ne!(today, DogWalk::new(number + 1).owners());
        }
    }

    #[test]
    fn a_walk_never_visits_a_home_twice() {
        for number in 0..10 {
            let owners = DogWalk::new(number).owners();
            assert!(owners[0] != owners[1] && owners[1] != owners[2] && owners[0] != owners[2]);
        }
    }

    #[test]
    fn dogs_only_hide_where_the_player_can_step() {
        let map = town();
        for (column, row) in HIDEOUTS {
            assert!(map[row][column].is_walkable(), "({column}, {row})");
        }
    }
}
