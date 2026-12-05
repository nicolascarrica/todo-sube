//! Money rules: inflation, the dollar, the errand pay and the goal.
//! Pure game logic. Prices depend on the day, and random rolls are passed in,
//! so it is easy to test.

/// How much prices rise from one day to the next (0.08 is 8%).
const DAILY_INFLATION: f64 = 0.08;
/// Pesos per US dollar on day 1.
const FIRST_DOLLAR_RATE: f64 = 1500.0;
/// The dollar never goes below this many pesos.
const MIN_DOLLAR_RATE: u64 = 1400;
/// How far the dollar can stray from inflation on a given day, in percent.
const MAX_SWING: i64 = 15;
/// What an errand pays on day 1, in pesos, for someone nobody knows yet.
const FIRST_ERRAND_PAY: f64 = 7500.0;
/// What handing out flyers pays on day 1, in pesos.
const FIRST_FLYERS_PAY: f64 = 3000.0;
/// What delivering a pizza on time pays on day 1, in pesos.
const FIRST_DELIVERY_PAY: f64 = 6000.0;
/// What walking the dogs pays on day 1, in pesos.
const FIRST_DOG_WALK_PAY: f64 = 8000.0;
/// What one street deal leaves on day 1, in pesos.
const FIRST_DEAL_GAIN: f64 = 6000.0;
/// What a used bike and a small motorbike cost on day 1, in pesos.
const FIRST_BIKE_PRICE: f64 = 7500.0;
const FIRST_MOTO_PRICE: f64 = 22500.0;
/// Cars are priced in dollars, so inflation does not move them.
pub const CAR_PRICE_DOLLARS: u64 = 40;
/// What one bet costs on day 1, in pesos.
const FIRST_STAKE: f64 = 3000.0;
/// What a packet of yerba costs on day 1, in pesos.
const FIRST_YERBA_PRICE: f64 = 1500.0;
/// Extra pay for each errand already completed (0.05 is 5% of the starting pay).
const FAME_BONUS: f64 = 0.05;
/// Errands after this many no longer raise the pay: it stops at half as much again.
const MAX_FAME: u32 = 10;
/// An errand without a fight pays this share of the paperwork one.
const SIMPLE_ERRAND_SHARE: f64 = 0.6;
const FIRST_STREET_STAKE: f64 = 5000.0;
const FIRST_GIG_PAY: f64 = 5000.0;
const FIRST_PHONE_PRICE: f64 = 30000.0;
const APP_FEE_PERCENT: u64 = 5;
/// The goal: what the house costs, in US dollars. It does not inflate.
pub const HOUSE_PRICE_DOLLARS: u64 = 150;

/// How the game ends, depending on how long it took to buy the house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// Fast.
    Great,
    /// Slower: a house, with damp walls.
    Damp,
    /// Very slow: the house is for the grandchildren.
    ForTheGrandchildren,
}

/// How many times more expensive things are on `day` than on day 1.
fn price_index(day: u32) -> f64 {
    (1.0 + DAILY_INFLATION).powf(f64::from(day.saturating_sub(1)))
}

/// Pesos per US dollar if it simply followed inflation.
pub fn dollar_trend(day: u32) -> u64 {
    (FIRST_DOLLAR_RATE * price_index(day)).round() as u64
}

/// The dollar on a given day: the trend, moved up or down by a random `roll`
/// from 0 to 99.
pub fn dollar_rate(day: u32, roll: u32) -> u64 {
    // Spreads the roll evenly from -MAX_SWING to +MAX_SWING.
    let swing = i64::from(roll.min(99)) * (2 * MAX_SWING + 1) / 100 - MAX_SWING;
    let rate = dollar_trend(day) as f64 * (100 + swing) as f64 / 100.0;
    (rate.round() as u64).max(MIN_DOLLAR_RATE)
}

pub fn yerba_price(day: u32) -> u64 {
    (FIRST_YERBA_PRICE * price_index(day)).round() as u64
}

/// Pay follows inflation, and grows with the errands already completed.
pub fn errand_pay(day: u32, completed: u32) -> u64 {
    let fame = 1.0 + FAME_BONUS * f64::from(completed.min(MAX_FAME));
    (FIRST_ERRAND_PAY * price_index(day) * fame).round() as u64
}

/// Errands without a fight pay less than the paperwork.
pub fn simple_errand_pay(day: u32, completed: u32) -> u64 {
    (errand_pay(day, completed) as f64 * SIMPLE_ERRAND_SHARE).round() as u64
}

/// What the people on the street ask for.
pub fn street_stake(day: u32) -> u64 {
    (FIRST_STREET_STAKE * price_index(day)).round() as u64
}

/// A job offered over the phone.
pub fn gig_pay(day: u32) -> u64 {
    (FIRST_GIG_PAY * price_index(day)).round() as u64
}

pub fn phone_price(day: u32) -> u64 {
    (FIRST_PHONE_PRICE * price_index(day)).round() as u64
}

/// Buying dollars from the phone is comfortable, and a bit more expensive.
pub fn app_rate(rate: u64) -> u64 {
    rate * (100 + APP_FEE_PERCENT) / 100
}

/// Flyers only follow inflation: nobody gets famous handing them out.
pub fn flyers_pay(day: u32) -> u64 {
    (FIRST_FLYERS_PAY * price_index(day)).round() as u64
}

pub fn delivery_pay(day: u32) -> u64 {
    (FIRST_DELIVERY_PAY * price_index(day)).round() as u64
}

pub fn dog_walk_pay(day: u32) -> u64 {
    (FIRST_DOG_WALK_PAY * price_index(day)).round() as u64
}

pub fn street_deal_gain(day: u32) -> u64 {
    (FIRST_DEAL_GAIN * price_index(day)).round() as u64
}

pub fn bike_price(day: u32) -> u64 {
    (FIRST_BIKE_PRICE * price_index(day)).round() as u64
}

pub fn moto_price(day: u32) -> u64 {
    (FIRST_MOTO_PRICE * price_index(day)).round() as u64
}

pub fn bet_stake(day: u32) -> u64 {
    (FIRST_STAKE * price_index(day)).round() as u64
}

/// How many whole dollars `pesos` can buy, and what they cost in pesos.
pub fn buy_dollars(pesos: u64, rate: u64) -> (u64, u64) {
    let dollars = pesos / rate;
    (dollars, dollars * rate)
}

pub fn ending(day: u32) -> Ending {
    match day {
        0..=16 => Ending::Great,
        17..=24 => Ending::Damp,
        _ => Ending::ForTheGrandchildren,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallet::Wallet;

    /// A good day: a dog walk, a pizza, and the neighbor every other day, minus a
    /// packet of yerba. Returns the day the house can be bought. `saves_in_dollars`
    /// says whether pesos go to the bank daily.
    fn days_to_buy_the_house(saves_in_dollars: bool) -> Option<u32> {
        let mut wallet = Wallet::new();
        let mut dollars = 0;
        for day in 1..=100 {
            wallet.earn(dog_walk_pay(day) + delivery_pay(day));
            if day % 2 == 1 {
                wallet.earn(simple_errand_pay(day, day / 2));
            }
            wallet.spend(yerba_price(day));

            let (bought, cost) = buy_dollars(wallet.balance(), dollar_trend(day));
            if saves_in_dollars {
                assert!(wallet.spend(cost));
                dollars += bought;
                if dollars >= HOUSE_PRICE_DOLLARS {
                    return Some(day);
                }
            } else if bought >= HOUSE_PRICE_DOLLARS {
                return Some(day);
            }
        }
        None
    }

    #[test]
    fn playing_well_gets_the_best_ending() {
        let day = days_to_buy_the_house(true).expect("the game must be winnable");
        assert_eq!(ending(day), Ending::Great, "took {day} days");
    }

    #[test]
    fn keeping_pesos_is_slower_than_buying_dollars() {
        let saving = days_to_buy_the_house(true).unwrap();
        let hoarding = days_to_buy_the_house(false).unwrap_or(u32::MAX);
        assert!(hoarding > saving, "{hoarding} vs {saving}");
    }

    #[test]
    fn everything_goes_up() {
        assert!(dollar_trend(2) > dollar_trend(1));
        assert!(yerba_price(2) > yerba_price(1));
        assert!(errand_pay(2, 0) > errand_pay(1, 0));
    }

    #[test]
    fn an_errand_is_worth_the_same_dollars_whatever_the_day() {
        for day in [1, 10, 30] {
            let dollars = errand_pay(day, 0) as f64 / dollar_trend(day) as f64;
            assert!((dollars - 5.0).abs() < 0.01, "day {day}: {dollars}");
        }
    }

    #[test]
    fn flyers_pay_less_than_an_errand_and_follow_inflation() {
        assert!(flyers_pay(1) < errand_pay(1, 0));
        assert!(flyers_pay(2) > flyers_pay(1));
    }

    #[test]
    fn the_dollar_can_go_down_from_one_day_to_the_next() {
        assert!(dollar_rate(3, 0) < dollar_rate(2, 99));
    }

    #[test]
    fn the_dollar_never_goes_below_the_floor() {
        assert_eq!(dollar_rate(1, 0), MIN_DOLLAR_RATE);
    }

    #[test]
    fn a_middle_roll_follows_the_trend() {
        assert_eq!(dollar_rate(5, 50), dollar_trend(5));
    }

    #[test]
    fn the_neighbor_alone_is_not_enough_for_a_good_ending() {
        let dollars: u64 = (1..=14)
            .step_by(2)
            .map(|day| errand_pay(day, day / 2) / dollar_trend(day))
            .sum();
        assert!(dollars < HOUSE_PRICE_DOLLARS / 2, "{dollars}");
    }

    #[test]
    fn fame_stops_raising_the_pay() {
        assert_eq!(errand_pay(1, MAX_FAME), errand_pay(1, MAX_FAME + 50));
    }

    #[test]
    fn only_whole_dollars_are_sold() {
        assert_eq!(buy_dollars(3500, 1500), (2, 3000));
    }
}
