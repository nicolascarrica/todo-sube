//! People on the street who are after the player's money. All invented.
//! Pure game logic: no rendering or input code lives here.

/// Who the player bumps into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stranger {
    /// Sells a miracle investment. It is never a miracle.
    CryptoSeller,
    /// Promises to get the paperwork stamped, for a price.
    Fixer,
    /// Wants the pesos. Dollars are safe from them.
    Snatcher,
}

/// A stranger standing somewhere today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passerby {
    pub kind: Stranger,
    pub at: (usize, usize),
}

/// Sidewalk tiles where a stranger may wait, along the busiest ways.
pub const SPOTS: [(usize, usize); 8] = [
    (14, 5),
    (20, 5),
    (15, 9),
    (22, 14),
    (14, 14),
    (6, 9),
    (30, 5),
    (37, 9),
];
/// Spots from this column on are hidden until the east side opens.
const EAST: usize = 27;

/// Who waits where today. `roll` goes from 0 to 99.
pub fn today(roll: u32, east_open: bool) -> Passerby {
    let kind = match roll % 3 {
        0 => Stranger::CryptoSeller,
        1 => Stranger::Fixer,
        _ => Stranger::Snatcher,
    };
    let open: Vec<_> = SPOTS
        .iter()
        .filter(|spot| east_open || spot.0 < EAST)
        .collect();
    let at = *open[(roll / 3) as usize % open.len()];
    Passerby { kind, at }
}

impl Passerby {
    /// Whether a player on `tile` is close enough to be stopped.
    pub fn reaches(self, tile: (usize, usize)) -> bool {
        self.at.0.abs_diff(tile.0) + self.at.1.abs_diff(tile.1) <= 1
    }
}

/// How the meeting ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deal {
    /// The player said no and walked on.
    Ignored,
    /// The player wanted to pay but did not have enough.
    TooPoor,
    /// The investment paid out this much, on top of the stake.
    Profit(u64),
    /// The money is gone.
    Scammed(u64),
    /// The fixer really got the paperwork stamped.
    Stamped(u64),
    /// The player outran the snatcher.
    Escaped,
    /// The snatcher took this much.
    Robbed(u64),
}

/// Percent chance that the investment actually pays.
const CRYPTO_ODDS: u32 = 20;
const CRYPTO_MULTIPLIER: u64 = 3;
/// Percent chance that the fixer delivers.
const FIXER_ODDS: u32 = 70;
/// Percent chance of getting away by running.
const ESCAPE_ODDS: u32 = 50;
/// Handing something over costs one tenth of the pesos.
const GIVE_DIVISOR: u64 = 10;
/// Being caught while running costs one third.
const CAUGHT_DIVISOR: u64 = 3;

/// Settles a meeting. `risk` is the player's answer: paying the seller or the fixer,
/// or running from the snatcher. `paperwork` says whether there is paperwork the
/// fixer could stamp. `roll` goes from 0 to 99.
pub fn settle(
    kind: Stranger,
    risk: bool,
    roll: u32,
    pesos: u64,
    stake: u64,
    paperwork: bool,
) -> Deal {
    match kind {
        Stranger::CryptoSeller | Stranger::Fixer if !risk => Deal::Ignored,
        Stranger::CryptoSeller | Stranger::Fixer if pesos < stake => Deal::TooPoor,
        Stranger::CryptoSeller if roll < CRYPTO_ODDS => {
            Deal::Profit(stake * (CRYPTO_MULTIPLIER - 1))
        }
        Stranger::CryptoSeller => Deal::Scammed(stake),
        Stranger::Fixer if paperwork && roll < FIXER_ODDS => Deal::Stamped(stake),
        Stranger::Fixer => Deal::Scammed(stake),
        Stranger::Snatcher if !risk => Deal::Robbed(pesos / GIVE_DIVISOR),
        Stranger::Snatcher if roll < ESCAPE_ODDS => Deal::Escaped,
        Stranger::Snatcher => Deal::Robbed(pesos / CAUGHT_DIVISOR),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spot_is_free_sidewalk() {
        let town = crate::map::town();
        for (column, row) in SPOTS {
            assert_eq!(
                town[row][column],
                crate::tile::Tile::Sidewalk,
                "{column},{row}"
            );
        }
    }

    #[test]
    fn nobody_waits_in_the_closed_part_of_town() {
        for roll in 0..100 {
            assert!(today(roll, false).at.0 < EAST);
        }
    }

    #[test]
    fn a_stranger_reaches_only_the_tiles_around() {
        let passerby = Passerby {
            kind: Stranger::Fixer,
            at: (5, 5),
        };
        assert!(passerby.reaches((4, 5)));
        assert!(passerby.reaches((5, 6)));
        assert!(!passerby.reaches((4, 4)));
    }

    #[test]
    fn saying_no_to_a_salesman_costs_nothing() {
        let deal = settle(Stranger::CryptoSeller, false, 0, 100, 50, false);
        assert_eq!(deal, Deal::Ignored);
    }

    #[test]
    fn the_investment_is_a_bad_bet_on_average() {
        let stake = 100;
        let back: u64 = (0..100)
            .map(
                |roll| match settle(Stranger::CryptoSeller, true, roll, stake, stake, false) {
                    Deal::Profit(gain) => stake + gain,
                    _ => 0,
                },
            )
            .sum();
        assert!(back < stake * 100);
    }

    #[test]
    fn the_fixer_cannot_stamp_what_does_not_exist() {
        let deal = settle(Stranger::Fixer, true, 0, 100, 50, false);
        assert_eq!(deal, Deal::Scammed(50));
    }

    #[test]
    fn running_is_a_gamble() {
        let run = |roll| settle(Stranger::Snatcher, true, roll, 300, 50, false);
        assert_eq!(run(0), Deal::Escaped);
        assert_eq!(run(99), Deal::Robbed(100));
        let give = settle(Stranger::Snatcher, false, 0, 300, 50, false);
        assert_eq!(give, Deal::Robbed(30));
    }
}
