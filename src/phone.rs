//! The cell phone: it shows the dollar and rings with job offers.
//! Pure game logic: no rendering or input code lives here.

use crate::tile::Place;

/// The phone the player carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phone {
    /// Cheap, with a cracked screen. It sometimes reads the dollar wrong.
    Cracked,
    /// Never wrong, rings more often and can buy dollars from anywhere.
    New,
}

/// Calls are possible when the roll reaches these values (rolls go from 0 to 99).
const CRACKED_CALL_FROM: u32 = 60;
const NEW_CALL_FROM: u32 = 30;
/// Where the jobs offered by phone are.
const WEST_JOBS: [Place; 3] = [Place::Building, Place::Market, Place::Agency];
const EAST_JOBS: [Place; 2] = [Place::Chalet, Place::Quiniela];
/// How far off a cracked screen reads, in percent.
const MISREAD_PERCENT: u64 = 20;

impl Phone {
    /// This morning's call, if any: where the offered job is.
    pub fn call(self, roll: u32, pick: u32, east_open: bool) -> Option<Place> {
        let from = match self {
            Phone::Cracked => CRACKED_CALL_FROM,
            Phone::New => NEW_CALL_FROM,
        };
        if roll < from {
            return None;
        }
        let mut jobs = WEST_JOBS.to_vec();
        if east_open {
            jobs.extend(EAST_JOBS);
        }
        Some(jobs[pick as usize % jobs.len()])
    }

    /// What the screen says the dollar costs. A cracked one is wrong one time in
    /// four, reading too high or too low.
    pub fn reading(self, rate: u64, roll: u32) -> u64 {
        match (self, roll % 8) {
            (Phone::Cracked, 6) => rate * (100 - MISREAD_PERCENT) / 100,
            (Phone::Cracked, 7) => rate * (100 + MISREAD_PERCENT) / 100,
            (Phone::Cracked | Phone::New, _) => rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_new_phone_never_misreads() {
        for roll in 0..100 {
            assert_eq!(Phone::New.reading(1500, roll), 1500);
        }
    }

    #[test]
    fn the_cracked_screen_is_wrong_one_time_in_four() {
        let wrong = (0..80)
            .filter(|&roll| Phone::Cracked.reading(1500, roll) != 1500)
            .count();
        assert_eq!(wrong, 20);
    }

    #[test]
    fn the_new_phone_rings_more_often() {
        let calls = |phone: Phone| {
            (0..100)
                .filter(|&roll| phone.call(roll, 0, false).is_some())
                .count()
        };
        assert!(calls(Phone::New) > calls(Phone::Cracked));
    }

    #[test]
    fn calls_never_send_the_player_to_the_closed_part_of_town() {
        for pick in 0..20 {
            let place = Phone::New.call(99, pick, false).unwrap();
            assert!(WEST_JOBS.contains(&place));
        }
    }
}
