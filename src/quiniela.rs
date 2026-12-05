//! The betting shop. The odds favor the house, as they do.

/// How many bets the shop takes from the player each day.
pub const DAILY_BETS: u32 = 3;

/// What the player can pick at the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Hard to hit, pays a lot.
    Head,
    /// Easier, pays double.
    Prizes,
    Leave,
}

impl Choice {
    /// The choice below this one in the menu, wrapping around.
    pub fn next(self) -> Self {
        match self {
            Choice::Head => Choice::Prizes,
            Choice::Prizes => Choice::Leave,
            Choice::Leave => Choice::Head,
        }
    }

    /// The choice above this one in the menu, wrapping around.
    pub fn previous(self) -> Self {
        self.next().next()
    }

    /// Chance of winning, in percent.
    pub fn chance(self) -> u32 {
        match self {
            Choice::Head => 10,
            Choice::Prizes => 45,
            Choice::Leave => 0,
        }
    }

    /// A winning bet returns the stake this many times.
    pub fn payout(self) -> u64 {
        match self {
            Choice::Head => 7,
            Choice::Prizes => 2,
            Choice::Leave => 0,
        }
    }

    /// What comes back for `stake` with a random `roll` from 0 to 99. Zero if lost.
    pub fn play(self, stake: u64, roll: u32) -> u64 {
        if roll < self.chance() {
            stake * self.payout()
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lucky_roll_pays_and_an_unlucky_one_does_not() {
        assert_eq!(Choice::Head.play(100, 9), 700);
        assert_eq!(Choice::Head.play(100, 10), 0);
        assert_eq!(Choice::Prizes.play(100, 44), 200);
    }

    #[test]
    fn the_house_always_has_the_edge() {
        for choice in [Choice::Head, Choice::Prizes] {
            assert!(u64::from(choice.chance()) * choice.payout() < 100);
        }
    }

    #[test]
    fn the_menu_goes_both_ways() {
        assert_eq!(Choice::Head.previous(), Choice::Leave);
        assert_eq!(Choice::Leave.next(), Choice::Head);
    }
}
