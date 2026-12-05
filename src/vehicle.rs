//! What the player can buy to get around faster. They are bought in order.

use crate::economy::{bike_price, moto_price, CAR_PRICE_DOLLARS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vehicle {
    Bike,
    Moto,
    Car,
}

/// Bikes and motorbikes are paid in pesos, like most everyday things.
/// Cars are priced in dollars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    Pesos(u64),
    Dollars(u64),
}

impl Vehicle {
    /// The one on sale for someone who owns `owned`. None after the car.
    pub fn next(owned: Option<Vehicle>) -> Option<Vehicle> {
        match owned {
            None => Some(Vehicle::Bike),
            Some(Vehicle::Bike) => Some(Vehicle::Moto),
            Some(Vehicle::Moto) => Some(Vehicle::Car),
            Some(Vehicle::Car) => None,
        }
    }

    /// The game level at which the agency starts selling it.
    pub fn level(self) -> u32 {
        match self {
            Vehicle::Bike => 1,
            Vehicle::Moto => 2,
            Vehicle::Car => 3,
        }
    }

    pub fn price(self, day: u32) -> Price {
        match self {
            Vehicle::Bike => Price::Pesos(bike_price(day)),
            Vehicle::Moto => Price::Pesos(moto_price(day)),
            Vehicle::Car => Price::Dollars(CAR_PRICE_DOLLARS),
        }
    }

    /// Seconds to cross one tile.
    pub fn step_seconds(self) -> f32 {
        match self {
            Vehicle::Bike => 0.16,
            Vehicle::Moto => 0.12,
            Vehicle::Car => 0.08,
        }
    }

    /// Extra steps before a pizza goes cold.
    pub fn extra_pizza_steps(self) -> u32 {
        match self {
            Vehicle::Bike => 4,
            Vehicle::Moto => 8,
            Vehicle::Car => 12,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_are_sold_in_order() {
        assert_eq!(Vehicle::next(None), Some(Vehicle::Bike));
        assert_eq!(Vehicle::next(Some(Vehicle::Moto)), Some(Vehicle::Car));
        assert_eq!(Vehicle::next(Some(Vehicle::Car)), None);
    }

    #[test]
    fn each_one_is_faster_than_the_one_before() {
        assert!(Vehicle::Moto.step_seconds() < Vehicle::Bike.step_seconds());
        assert!(Vehicle::Car.step_seconds() < Vehicle::Moto.step_seconds());
    }

    #[test]
    fn peso_prices_follow_inflation_and_the_car_does_not() {
        assert_ne!(Vehicle::Bike.price(1), Vehicle::Bike.price(5));
        assert_eq!(Vehicle::Car.price(1), Vehicle::Car.price(5));
    }
}
