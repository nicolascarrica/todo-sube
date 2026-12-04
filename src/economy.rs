//! Money rules: inflation, the dollar, the errand pay and the goal.
//! Pure game logic. Every price depends only on the day, so it is easy to test.

/// How much prices rise from one day to the next (0.08 is 8%).
const DAILY_INFLATION: f64 = 0.08;
/// Pesos per US dollar on day 1.
const FIRST_DOLLAR_RATE: f64 = 1000.0;
/// What an errand pays on day 1, in pesos, for someone nobody knows yet.
const FIRST_ERRAND_PAY: f64 = 5000.0;
/// What handing out flyers pays on day 1, in pesos.
const FIRST_FLYERS_PAY: f64 = 2000.0;
/// What a packet of yerba costs on day 1, in pesos.
const FIRST_YERBA_PRICE: f64 = 1000.0;
/// Extra pay for each errand already completed (0.1 is 10% of the starting pay).
const FAME_BONUS: f64 = 0.1;
/// Errands after this many no longer raise the pay: it stops at triple.
const MAX_FAME: u32 = 20;
/// The goal: what the house costs, in US dollars. It does not inflate.
pub const HOUSE_PRICE_DOLLARS: u64 = 100;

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

/// Pesos needed to buy one US dollar.
pub fn dollar_rate(day: u32) -> u64 {
    (FIRST_DOLLAR_RATE * price_index(day)).round() as u64
}

pub fn yerba_price(day: u32) -> u64 {
    (FIRST_YERBA_PRICE * price_index(day)).round() as u64
}

/// Pay follows inflation, and grows with the errands already completed.
pub fn errand_pay(day: u32, completed: u32) -> u64 {
    let fame = 1.0 + FAME_BONUS * f64::from(completed.min(MAX_FAME));
    (FIRST_ERRAND_PAY * price_index(day) * fame).round() as u64
}

/// Flyers only follow inflation: nobody gets famous handing them out.
pub fn flyers_pay(day: u32) -> u64 {
    (FIRST_FLYERS_PAY * price_index(day)).round() as u64
}

/// How many whole dollars `pesos` can buy, and what they cost in pesos.
pub fn buy_dollars(pesos: u64, day: u32) -> (u64, u64) {
    let rate = dollar_rate(day);
    let dollars = pesos / rate;
    (dollars, dollars * rate)
}

pub fn ending(day: u32) -> Ending {
    match day {
        0..=15 => Ending::Great,
        16..=25 => Ending::Damp,
        _ => Ending::ForTheGrandchildren,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallet::Wallet;

    /// Plays one errand and one packet of yerba per day. Returns the day the house
    /// can be bought. `saves_in_dollars` says whether pesos go to the bank daily.
    fn days_to_buy_the_house(saves_in_dollars: bool) -> Option<u32> {
        let mut wallet = Wallet::new();
        let mut dollars = 0;
        for day in 1..=100 {
            wallet.earn(errand_pay(day, day - 1));
            wallet.spend(yerba_price(day));

            let (bought, cost) = buy_dollars(wallet.balance(), day);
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
        assert!(dollar_rate(2) > dollar_rate(1));
        assert!(yerba_price(2) > yerba_price(1));
        assert!(errand_pay(2, 0) > errand_pay(1, 0));
    }

    #[test]
    fn an_errand_is_worth_the_same_dollars_whatever_the_day() {
        for day in [1, 10, 30] {
            let dollars = errand_pay(day, 0) as f64 / dollar_rate(day) as f64;
            assert!((dollars - 5.0).abs() < 0.01, "day {day}: {dollars}");
        }
    }

    #[test]
    fn flyers_pay_less_than_an_errand_and_follow_inflation() {
        assert!(flyers_pay(1) < errand_pay(1, 0));
        assert!(flyers_pay(2) > flyers_pay(1));
    }

    #[test]
    fn fame_stops_raising_the_pay() {
        assert_eq!(errand_pay(1, MAX_FAME), errand_pay(1, MAX_FAME + 50));
    }

    #[test]
    fn only_whole_dollars_are_sold() {
        assert_eq!(buy_dollars(2500, 1), (2, 2000));
    }
}
