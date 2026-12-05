//! Changing dollars on the street ("arbolito"): not exactly legal, pays very well.
//! Every deal adds to the pot, and makes the inspector more likely to show up.

/// Chance of getting caught on the first deal, in percent.
const FIRST_RISK: u32 = 10;
/// How much the chance grows with each deal already made.
const RISK_PER_DEAL: u32 = 12;
const MAX_RISK: u32 = 90;

/// One shift on the street corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shift {
    /// Pesos earned so far, lost if the inspector shows up.
    pub pot: u64,
    pub deals: u32,
    /// The highlighted answer: offer again, or walk away with the pot.
    pub offering: bool,
}

impl Shift {
    pub fn new() -> Self {
        Shift {
            pot: 0,
            deals: 0,
            offering: true,
        }
    }

    /// Chance that the next deal ends with the inspector, in percent.
    pub fn risk(self) -> u32 {
        (FIRST_RISK + RISK_PER_DEAL * self.deals).min(MAX_RISK)
    }

    /// Tries one more deal worth `gain` pesos, with a random `roll` from 0 to 99.
    /// Returns false if the inspector showed up.
    pub fn deal(&mut self, gain: u64, roll: u32) -> bool {
        if roll < self.risk() {
            return false;
        }
        self.pot += gain;
        self.deals += 1;
        // Walking away is highlighted, so mashing confirm never gambles the pot.
        self.offering = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_deal_fills_the_pot_and_raises_the_risk() {
        let mut shift = Shift::new();
        let before = shift.risk();
        assert!(shift.deal(100, 99));
        assert!(shift.deal(100, 99));
        assert_eq!(shift.pot, 200);
        assert!(shift.risk() > before);
    }

    #[test]
    fn a_low_roll_brings_the_inspector() {
        let mut shift = Shift::new();
        assert!(!shift.deal(100, 0));
        assert_eq!(shift.pot, 0);
    }

    #[test]
    fn the_risk_never_reaches_certainty() {
        let mut shift = Shift::new();
        shift.deals = 50;
        assert_eq!(shift.risk(), MAX_RISK);
    }
}
