use crate::tile::Place;

/// Where orders go, in turn, and how many steps each pizza stays warm.
const ROUTES: [(Place, u32); 3] = [
    (Place::Chalet, 24),
    (Place::Building, 28),
    (Place::Bank, 41),
];

/// A pizza on its way. It goes cold after too many steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivery {
    pub target: Place,
    pub steps_left: u32,
}

impl Delivery {
    /// The next order, given how many have been taken before.
    pub fn order(number: usize) -> Self {
        let (target, steps_left) = ROUTES[number % ROUTES.len()];
        Delivery { target, steps_left }
    }

    /// Counts one step. Returns true if the pizza just went cold.
    pub fn step(&mut self) -> bool {
        self.steps_left = self.steps_left.saturating_sub(1);
        self.steps_left == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{steps_between, town};

    #[test]
    fn orders_take_turns() {
        assert_ne!(Delivery::order(0).target, Delivery::order(1).target);
        assert_eq!(Delivery::order(0), Delivery::order(ROUTES.len()));
    }

    #[test]
    fn the_pizza_goes_cold_after_its_last_step() {
        let mut delivery = Delivery {
            target: Place::Bank,
            steps_left: 2,
        };
        assert!(!delivery.step());
        assert!(delivery.step());
    }

    #[test]
    fn every_route_can_be_ridden_in_time_with_some_slack() {
        for (target, limit) in ROUTES {
            let shortest = steps_between(&town(), Place::Pizzeria, target);
            assert!(shortest + 3 <= limit, "{target:?}: {shortest} of {limit}");
        }
    }
}
