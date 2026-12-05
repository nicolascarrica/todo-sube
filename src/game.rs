use crate::arbolito::Shift;
use crate::city;
use crate::delivery::Delivery;
use crate::dogs::DogWalk;
use crate::economy::{
    app_rate, bet_stake, buy_dollars, delivery_pay, dog_walk_pay, dollar_rate, dollar_trend,
    ending, errand_pay, flyers_pay, gig_pay, phone_price, simple_errand_pay, street_deal_gain,
    street_stake, Ending, HOUSE_PRICE_DOLLARS,
};
use crate::encounter::{Action, Encounter, Outcome, Phase};
use crate::errand::{Errand, Task, DAYS_BETWEEN_ERRANDS};
use crate::flyers::Flyers;
use crate::map::{neighborhood, town, Map};
use crate::phone::Phone;
use crate::player::{Direction, Player};
use crate::quiniela::{Choice, DAILY_BETS};
use crate::street::{self, Deal, Passerby, Stranger};
use crate::text;
use crate::tile::{Place, Tile};
use crate::vehicle::{Price, Vehicle};
use crate::wallet::Wallet;

/// What happens when a dialog is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Then {
    Walk,
    Fight,
    Sleep,
}

/// Who is paying the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Errand,
    Flyers,
    Delivery,
    Dogs,
    Arbolito,
    /// Offered over the phone.
    Gig,
}

/// What the player should do next, shown while walking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    TalkToNeighbor,
    GoToWindow,
    PayBill,
    FetchPackage,
    BuyGroceries,
    CollectFromNeighbor,
    VisitKiosk,
    DeliverFlyers,
    CollectAtKiosk,
    VisitPizzeria,
    DeliverPizza { target: Place, steps_left: u32 },
    VisitVet,
    PickUpDog { owner: Place },
    CatchDog { at: (usize, usize) },
    ReturnDogs,
    VisitChanger,
    BuyHouse,
    DrinkMate,
    Sleep,
    DoGig { place: Place },
}

/// What the game is doing right now. Each state accepts different input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// The opening pages that explain the goal and the controls.
    Intro { page: usize },
    /// The player moves around the map.
    Walking,
    /// A dialog box is open; the player cannot move until it is closed.
    Reading { message: &'static str, then: Then },
    /// A dialog announcing money just received.
    Payment { job: Job, pesos: u64 },
    /// The dialog on waking up, announcing how the dollar moved.
    NewDay { previous_rate: u64 },
    /// The bank asks whether to turn pesos into dollars. `buy` is the highlighted answer.
    Exchanging { buy: bool },
    /// A shift as a street money changer.
    Hustling(Shift),
    /// The inspector showed up and took a fine.
    Caught { fine: u64 },
    /// The agency offers a vehicle. `buy` is the highlighted answer.
    Shopping { vehicle: Vehicle, buy: bool },
    /// At the betting counter, with one option highlighted.
    Betting(Choice),
    /// The result of a bet: what came back, zero if lost.
    BetResult { prize: u64 },
    /// The real estate office offers the house. `buy` is the highlighted answer.
    HouseOffer { buy: bool },
    /// The house is bought: how the story ends.
    Finale(Ending),
    /// The numbers of the run. `again` is the highlighted answer: starting over.
    Summary { again: bool },
    /// Someone on the street wants money. `risk` is the highlighted answer: paying
    /// them, or running from the snatcher.
    Accosted { kind: Stranger, risk: bool },
    /// How the meeting on the street ended.
    StreetDeal(Deal),
    /// The phone rings with a job at `place`. `accept` is the highlighted answer.
    Ringing { place: Place, accept: bool },
    /// Looking at the cracked phone.
    PhoneScreen,
    /// Buying dollars from the new phone. `buy` is the highlighted answer.
    App { buy: bool },
    /// The supermarket offers a new phone. `buy` is the highlighted answer.
    PhoneShop { buy: bool },
    /// A turn-based encounter takes over the screen.
    Fighting(Encounter),
}

/// Time it takes to walk from one tile to the next.
const STEP_SECONDS: f32 = 0.22;
/// Riding the delivery bike is faster than walking.
const RIDING_STEP_SECONDS: f32 = 0.13;

/// Where the neighbor stands, as (column, row).
pub const NEIGHBOR: (usize, usize) = (7, 5);
/// Where the money changer stands, once the player knows about this job.
pub const CHANGER: (usize, usize) = (16, 15);
/// Where the player starts: just outside home.
pub const START: (usize, usize) = (4, 5);

/// How many activities the player can do before having to sleep.
pub const DAILY_ENERGY: u32 = 2;
/// How many mates give energy back each day.
const DAILY_MATES: u32 = 2;
/// The inspector keeps this fraction of the player's pesos: one in four.
const FINE_DIVISOR: u64 = 4;

/// How many past tiles are remembered: enough for three dogs in a row.
const TRAIL_LENGTH: usize = 4;

/// A dog walking behind the player, ready to be drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Follower {
    /// Which dog of the walk, so each one keeps its own color.
    pub dog: usize,
    /// In tiles, fractional while moving.
    pub position: (f32, f32),
    pub moving: bool,
    pub facing_left: bool,
}

/// A step in progress. `Player` already holds the destination tile.
#[derive(Debug, Clone, Copy)]
struct Step {
    from: (usize, usize),
    /// Goes from 0.0 (just left) to 1.0 (arrived).
    progress: f32,
}

/// Everything that changes while playing.
pub struct Game {
    pub map: Map,
    pub player: Player,
    pub state: State,
    step: Option<Step>,
    steps_taken: u32,
    /// The tiles the player just left, the most recent first.
    trail: [(usize, usize); TRAIL_LENGTH],
    pub errand: Errand,
    pub flyers: Flyers,
    flyer_rounds_completed: u32,
    /// The pizza being delivered, if any.
    pub delivery: Option<Delivery>,
    orders_taken: usize,
    /// The dog walk in progress, if any.
    pub dogs: Option<DogWalk>,
    walks_taken: usize,
    /// Whether the east side of town is open.
    pub expanded: bool,
    /// Spent by trying the paperwork or taking flyers; sleeping restores it.
    pub energy: u32,
    pub mates_left: u32,
    deliveries_paid: u32,
    walks_paid: u32,
    /// Whether the street corner job is available.
    pub changer_open: bool,
    /// The best vehicle owned.
    pub vehicle: Option<Vehicle>,
    pub bets_left: u32,
    pub owns_house: bool,
    /// Paid jobs finished, for the summary at the end.
    pub jobs_done: u32,
    /// Pesos taken by scams, snatchers and fines, for the summary at the end.
    pub street_losses: u64,
    pub phone: Phone,
    /// What the phone showed this morning, which may be wrong.
    pub phone_rate: u64,
    /// This morning's call, not yet answered.
    call: Option<Place>,
    /// A job accepted over the phone, to be done today.
    pub gig: Option<Place>,
    /// Whoever is waiting on the street today.
    pub passerby: Option<Passerby>,
    /// Starts at 1 and advances only by sleeping.
    pub day: u32,
    errands_completed: u32,
    /// The day the neighbor last paid.
    errand_paid_on: u32,
    pub wallet: Wallet,
    /// US dollars saved. Inflation does not touch them.
    pub dollars: u64,
    /// Today's price of one dollar, in pesos. It changes while sleeping.
    pub dollar_rate: u64,
}

impl Game {
    pub fn new(map: Map, player: Player) -> Self {
        let trail = [(player.column, player.row); TRAIL_LENGTH];
        Game {
            map,
            trail,
            player,
            state: State::Walking,
            step: None,
            steps_taken: 0,
            errand: Errand::NotOffered,
            flyers: Flyers::NotCarrying,
            flyer_rounds_completed: 0,
            delivery: None,
            orders_taken: 0,
            dogs: None,
            walks_taken: 0,
            expanded: false,
            energy: DAILY_ENERGY,
            mates_left: DAILY_MATES,
            deliveries_paid: 0,
            walks_paid: 0,
            changer_open: false,
            vehicle: None,
            bets_left: DAILY_BETS,
            owns_house: false,
            jobs_done: 0,
            street_losses: 0,
            phone: Phone::Cracked,
            phone_rate: dollar_trend(1),
            call: None,
            gig: None,
            passerby: None,
            day: 1,
            errands_completed: 0,
            errand_paid_on: 0,
            wallet: Wallet::new(),
            dollars: 0,
            dollar_rate: dollar_trend(1),
        }
    }

    /// A game from the very beginning: the closed neighborhood and the intro.
    pub fn from_the_start() -> Self {
        let mut map = neighborhood();
        city::dress(&mut map, 1);
        let mut game = Game::new(map, Player::new(START.0, START.1));
        game.start_intro();
        game
    }

    /// What the neighbor is asking for at the moment.
    pub fn task(&self) -> Task {
        Task::number(self.errands_completed)
    }

    /// Does the neighbor's errand at `place`, if that is where it gets done.
    /// The paperwork is not here: it takes a fight at the window.
    fn do_errand_at(&mut self, place: Place) -> bool {
        let task = self.task();
        let here = task != Task::Paperwork && task.place() == place;
        if self.errand != Errand::Accepted || !here {
            return false;
        }
        if self.energy == 0 {
            self.read(text::TASK_TIRED);
        } else {
            self.energy -= 1;
            self.errand = Errand::Done;
            self.read(text::task_done(task));
        }
        true
    }

    /// Shows the opening pages.
    pub fn start_intro(&mut self) {
        self.state = State::Intro { page: 0 };
    }

    /// The most useful thing to do now. Money waiting to be collected comes first.
    pub fn hint(&self) -> Hint {
        if let Some(Delivery { target, steps_left }) = self.delivery {
            Hint::DeliverPizza { target, steps_left }
        } else if let Some(walk) = self.dogs {
            match (walk.loose, walk.next_owner()) {
                (Some(at), _) => Hint::CatchDog { at },
                (None, Some(owner)) => Hint::PickUpDog { owner },
                (None, None) => Hint::ReturnDogs,
            }
        } else if let Some(place) = self.gig {
            Hint::DoGig { place }
        } else if !self.owns_house && self.dollars >= HOUSE_PRICE_DOLLARS {
            Hint::BuyHouse
        } else if self.errand == Errand::Done {
            Hint::CollectFromNeighbor
        } else if self.flyers.all_delivered() {
            Hint::CollectAtKiosk
        } else if self.flyers != Flyers::NotCarrying {
            Hint::DeliverFlyers
        } else if self.energy == 0 && self.mates_left > 0 {
            Hint::DrinkMate
        } else if self.energy == 0 {
            Hint::Sleep
        } else if self.changer_open {
            Hint::VisitChanger
        } else if self.expanded && self.orders_taken == 0 {
            Hint::VisitPizzeria
        } else if self.expanded && self.walks_taken == 0 {
            Hint::VisitVet
        } else {
            match self.errand {
                Errand::NotOffered => Hint::TalkToNeighbor,
                Errand::Accepted => match self.task() {
                    Task::Paperwork => Hint::GoToWindow,
                    Task::Bill => Hint::PayBill,
                    Task::Package => Hint::FetchPackage,
                    Task::Groceries => Hint::BuyGroceries,
                },
                Errand::Done | Errand::Paid => Hint::VisitKiosk,
            }
        }
    }

    /// Starts a step. Ignored while a dialog is open or a step is still in progress.
    pub fn walk(&mut self, direction: Direction) {
        match self.state {
            State::Walking => {}
            State::Intro { .. }
            | State::Hustling(_)
            | State::Shopping { .. }
            | State::Betting(_)
            | State::HouseOffer { .. }
            | State::Finale(_)
            | State::Summary { .. }
            | State::BetResult { .. }
            | State::Caught { .. }
            | State::Accosted { .. }
            | State::StreetDeal(_)
            | State::Ringing { .. }
            | State::PhoneScreen
            | State::App { .. }
            | State::PhoneShop { .. }
            | State::Reading { .. }
            | State::Payment { .. }
            | State::NewDay { .. }
            | State::Exchanging { .. }
            | State::Fighting(_) => return,
        }
        if self.step.is_some() {
            return;
        }
        // People to talk to are in the way: turn to face them, but stay put.
        let ahead = self.player.next_tile(direction);
        if ahead == Some(NEIGHBOR) || (self.changer_open && ahead == Some(CHANGER)) {
            self.player.facing = direction;
            return;
        }

        let from = (self.player.column, self.player.row);
        if self.player.try_move(direction, &self.map) {
            self.trail.rotate_right(1);
            self.trail[0] = from;
            self.step = Some(Step {
                from,
                progress: 0.0,
            });
        }
    }

    /// How far into the game the player is, from 1 to 3.
    pub fn level(&self) -> u32 {
        if self.changer_open {
            3
        } else if self.expanded {
            2
        } else {
            1
        }
    }

    /// Whether the player is shown in their car. Dogs are walked on foot.
    pub fn is_driving(&self) -> bool {
        self.vehicle == Some(Vehicle::Car) && self.dogs.is_none()
    }

    /// The two-wheeler the player is shown on: their own, or the bike the pizzeria lends.
    pub fn riding(&self) -> Option<Vehicle> {
        if self.dogs.is_some() {
            return None;
        }
        match self.vehicle {
            Some(Vehicle::Bike) => Some(Vehicle::Bike),
            Some(Vehicle::Moto) => Some(Vehicle::Moto),
            Some(Vehicle::Car) => None,
            None => self.delivery.map(|_| Vehicle::Bike),
        }
    }

    /// Time to cross one tile with whatever the player is using.
    fn step_seconds(&self) -> f32 {
        if self.dogs.is_some() {
            return STEP_SECONDS;
        }
        let own = self.vehicle.map_or(STEP_SECONDS, Vehicle::step_seconds);
        match self.delivery {
            Some(_) => own.min(RIDING_STEP_SECONDS), // The pizzeria lends a bike.
            None => own,
        }
    }

    /// Advances time by `seconds`.
    pub fn update(&mut self, seconds: f32) {
        // Read before borrowing the step, which needs `self` mutably.
        let duration = self.step_seconds();
        let Some(step) = &mut self.step else {
            return;
        };
        step.progress += seconds / duration;
        if step.progress < 1.0 {
            return;
        }

        self.step = None;
        self.steps_taken += 1;

        let tile = self.map[self.player.row][self.player.column];
        let position = (self.player.column, self.player.row);
        if self.dogs.as_mut().is_some_and(|walk| walk.catch(position)) {
            self.read(text::DOG_CAUGHT);
            return;
        }
        if let Some(delivery) = &mut self.delivery {
            // Reaching the customer with the very last step still counts.
            if tile == Tile::Door(delivery.target) {
                self.delivery = None;
                self.deliveries_paid += 1;
                self.pay(Job::Delivery, delivery_pay(self.day));
                return;
            }
            if delivery.step() {
                self.delivery = None;
                self.read(text::PIZZA_COLD);
                return;
            }
        }

        // React only on arrival, so bumping a wall while on a door does nothing.
        if let Tile::Door(place) = tile {
            self.arrive_at(place);
        } else if self.delivery.is_none() {
            self.meet_passerby(position);
        }
    }

    /// Stops the player if today's stranger is next to `tile`. They only try once.
    fn meet_passerby(&mut self, tile: (usize, usize)) {
        let Some(passerby) = self.passerby.filter(|passerby| passerby.reaches(tile)) else {
            return;
        };
        self.passerby = None;
        if passerby.kind == Stranger::Snatcher && self.wallet.balance() == 0 {
            self.read(text::NOTHING_TO_STEAL);
            return;
        }
        // The careful answer starts highlighted.
        self.state = State::Accosted {
            kind: passerby.kind,
            risk: false,
        };
    }

    fn answer_passerby(&mut self, kind: Stranger, risk: bool, roll: u32) {
        let paperwork = self.errand == Errand::Accepted && self.task() == Task::Paperwork;
        let stake = street_stake(self.day);
        let deal = street::settle(kind, risk, roll, self.wallet.balance(), stake, paperwork);
        match deal {
            Deal::Ignored => {
                self.state = State::Walking;
                return;
            }
            Deal::TooPoor | Deal::Escaped => {}
            Deal::Profit(gain) => self.wallet.earn(gain),
            Deal::Scammed(lost) | Deal::Robbed(lost) => {
                self.street_losses = self.street_losses.saturating_add(lost);
                let paid = self.wallet.spend(lost);
                debug_assert!(paid, "never more than the balance");
            }
            Deal::Stamped(cost) => {
                let paid = self.wallet.spend(cost);
                debug_assert!(paid, "never more than the balance");
                self.errand = Errand::Done;
            }
        }
        self.state = State::StreetDeal(deal);
    }

    /// Takes the phone out of the pocket.
    pub fn use_phone(&mut self) {
        if self.state != State::Walking || self.step.is_some() {
            return;
        }
        let affordable = buy_dollars(self.wallet.balance(), app_rate(self.dollar_rate)).0 > 0;
        self.state = match self.phone {
            Phone::New if affordable => State::App { buy: false },
            Phone::New | Phone::Cracked => State::PhoneScreen,
        };
    }

    /// Does the job accepted over the phone, if it is at `place`.
    fn do_gig_at(&mut self, place: Place) -> bool {
        if self.gig != Some(place) {
            return false;
        }
        if self.energy == 0 {
            self.read(text::TASK_TIRED);
        } else {
            self.energy -= 1;
            self.gig = None;
            self.pay(Job::Gig, gig_pay(self.day));
        }
        true
    }

    fn buy_phone(&mut self) {
        if self.wallet.spend(phone_price(self.day)) {
            self.phone = Phone::New;
            self.phone_rate = self.dollar_rate;
            self.read(text::PHONE_BOUGHT);
        } else {
            self.read(text::PHONE_TOO_POOR);
        }
    }

    fn arrive_at(&mut self, place: Place) {
        // A job from a call comes before anything else at that door.
        if self.do_gig_at(place) {
            return;
        }
        let (message, then) = match place {
            Place::Home if self.owns_house => (text::OWN_HOME, Then::Sleep),
            Place::Home => (text::HOME, Then::Sleep),
            Place::Realty => return self.visit_realty(),
            Place::Market if self.do_errand_at(place) => return,
            Place::Market if self.phone == Phone::Cracked => {
                self.state = State::PhoneShop { buy: false };
                return;
            }
            Place::Market => (text::MARKET, Then::Walk),
            Place::Vet => return self.visit_vet(),
            Place::Kiosk => return self.visit_kiosk(),
            Place::Pizzeria => return self.visit_pizzeria(),
            Place::Agency => return self.visit_agency(),
            Place::Quiniela => return self.visit_quiniela(),
            Place::Chalet if self.pick_up_dog(place) => return,
            Place::Chalet => (text::CHALET, Then::Walk),
            Place::Ph | Place::Duplex | Place::Cottage if self.pick_up_dog(place) => return,
            Place::Ph | Place::Duplex | Place::Cottage => (text::NOBODY_HOME, Then::Walk),
            Place::Bank if self.flyers.deliver(place) => (text::FLYER_AT_BANK, Then::Walk),
            Place::Bank if self.do_errand_at(place) => return,
            Place::Bank if self.pick_up_dog(place) => return,
            Place::Bank => return self.visit_bank(),
            Place::Building if self.flyers.deliver(place) => (text::FLYER_AT_BUILDING, Then::Walk),
            Place::Building if self.do_errand_at(place) => return,
            Place::Building if self.pick_up_dog(place) => return,
            Place::Building => (text::BUILDING, Then::Walk),
            Place::PaperworkWindow => match self.errand {
                // Other errands have nothing to do at this window.
                Errand::Accepted if self.task() != Task::Paperwork => {
                    (text::DOOR_NOTHING, Then::Walk)
                }
                Errand::NotOffered => (text::DOOR_NOTHING, Then::Walk),
                Errand::Accepted if self.energy == 0 => (text::DOOR_TIRED, Then::Walk),
                Errand::Accepted => (text::DOOR_GREETING, Then::Fight),
                Errand::Done | Errand::Paid => (text::DOOR_DONE, Then::Walk),
            },
        };
        self.state = State::Reading { message, then };
    }

    /// Offers dollars, if the player can afford at least one.
    fn visit_bank(&mut self) {
        match buy_dollars(self.wallet.balance(), self.dollar_rate) {
            (0, _) => self.read(text::BANK_TOO_POOR),
            // "No" starts highlighted, so mashing confirm never buys by accident.
            _ => self.state = State::Exchanging { buy: false },
        }
    }

    /// Turns as many pesos as possible into whole dollars.
    fn exchange_at(&mut self, rate: u64) {
        let (dollars, cost) = buy_dollars(self.wallet.balance(), rate);
        if self.wallet.spend(cost) {
            self.dollars += dollars;
            self.read(text::BANK_BOUGHT);
        }
    }

    /// Hands out the next order, if the player is free and has energy.
    fn visit_pizzeria(&mut self) {
        let message = if self.dogs.is_some() {
            text::PIZZA_NO_DOGS
        } else if self.delivery.is_some() {
            text::PIZZA_HURRY
        } else if self.energy == 0 {
            text::PIZZA_TIRED
        } else {
            self.energy -= 1;
            let mut order = Delivery::order(self.orders_taken);
            order.steps_left += self.vehicle.map_or(0, Vehicle::extra_pizza_steps);
            self.orders_taken += 1;
            self.delivery = Some(order);
            text::PIZZA_ORDER
        };
        self.read(message);
    }

    /// Pays for a finished walk, or starts a new one.
    fn visit_vet(&mut self) {
        let message = match self.dogs {
            Some(walk) if walk.is_complete() => {
                self.dogs = None;
                self.walks_paid += 1;
                self.pay(Job::Dogs, dog_walk_pay(self.day));
                return;
            }
            Some(_) => text::VET_WAITING,
            None if self.delivery.is_some() => text::VET_NO_PIZZA,
            None if self.energy == 0 => text::VET_TIRED,
            None => {
                self.energy -= 1;
                self.dogs = Some(DogWalk::new(self.walks_taken));
                self.walks_taken += 1;
                text::VET_OFFER
            }
        };
        self.read(message);
    }

    /// Picks up a dog at `place`, if the walk has one waiting there.
    fn pick_up_dog(&mut self, place: Place) -> bool {
        let Some(walk) = &mut self.dogs else {
            return false;
        };
        if !walk.pick_up(place) {
            return false;
        }
        let message = if walk.loose.is_some() {
            text::DOG_ESCAPED
        } else {
            text::DOG_PICKED
        };
        self.read(message);
        true
    }

    /// Test shortcut: go up one level, rested and next to what it adds.
    #[cfg(debug_assertions)]
    pub fn cheat_next_level(&mut self) {
        if self.expanded {
            self.changer_open = true;
            self.teleport((CHANGER.0 - 1, CHANGER.1));
            self.player.facing = Direction::Right;
        } else {
            self.expanded = true;
            self.open_town();
            self.teleport((30, 5));
        }
    }

    #[cfg(debug_assertions)]
    fn teleport(&mut self, (column, row): (usize, usize)) {
        self.player = Player::new(column, row);
        self.trail = [(column, row); TRAIL_LENGTH];
        self.step = None;
        self.energy = DAILY_ENERGY;
        self.state = State::Walking;
    }

    /// Test shortcut: a stranger right in front of the player, a different one each time.
    #[cfg(debug_assertions)]
    pub fn cheat_stranger(&mut self) {
        let kind = match self.passerby.map(|passerby| passerby.kind) {
            Some(Stranger::CryptoSeller) => Stranger::Fixer,
            Some(Stranger::Fixer) => Stranger::Snatcher,
            Some(Stranger::Snatcher) | None => Stranger::CryptoSeller,
        };
        // Two tiles ahead, so that one step meets them.
        let ahead = self.player.next_tile(self.player.facing);
        if let Some((column, row)) = ahead {
            let (column, row) = match self.player.facing {
                Direction::Up => (column, row.saturating_sub(1)),
                Direction::Down => (column, row + 1),
                Direction::Left => (column.saturating_sub(1), row),
                Direction::Right => (column + 1, row),
            };
            self.passerby = Some(Passerby {
                kind,
                at: (column, row),
            });
        }
    }

    /// Test shortcut: the phone rings right now.
    #[cfg(debug_assertions)]
    pub fn cheat_call(&mut self) {
        if let Some(place) = self.phone.call(99, self.day, self.expanded) {
            self.state = State::Ringing {
                place,
                accept: false,
            };
        }
    }

    /// Test shortcut: the house is bought right now.
    #[cfg(debug_assertions)]
    pub fn cheat_ending(&mut self) {
        if self.state == State::Walking && !self.owns_house {
            self.dollars += HOUSE_PRICE_DOLLARS;
            self.buy_house();
        }
    }

    /// Test shortcut: free pesos and dollars.
    #[cfg(debug_assertions)]
    pub fn cheat_money(&mut self) {
        self.wallet.earn(100_000);
        self.dollars += 50;
    }

    /// Test shortcut: full energy without sleeping.
    #[cfg(debug_assertions)]
    pub fn cheat_energy(&mut self) {
        self.energy = DAILY_ENERGY;
    }

    fn visit_realty(&mut self) {
        if self.owns_house {
            self.read(text::REALTY_SOLD);
        } else if self.dollars < HOUSE_PRICE_DOLLARS {
            self.read(text::REALTY_TOO_POOR);
        } else {
            self.state = State::HouseOffer { buy: false };
        }
    }

    /// Pays for the house. The ending depends on how many days it took.
    fn buy_house(&mut self) {
        let Some(left) = self.dollars.checked_sub(HOUSE_PRICE_DOLLARS) else {
            return;
        };
        self.dollars = left;
        self.owns_house = true;
        self.state = State::Finale(ending(self.day));
    }

    /// Opens the betting menu, if the player may still bet today.
    fn visit_quiniela(&mut self) {
        if self.bets_left == 0 {
            self.read(text::BETS_OVER);
        } else if self.wallet.balance() < bet_stake(self.day) {
            self.read(text::BETS_TOO_POOR);
        } else {
            // "Leave" starts highlighted, so mashing confirm never gambles.
            self.state = State::Betting(Choice::Leave);
        }
    }

    fn bet(&mut self, choice: Choice, roll: u32) {
        let stake = bet_stake(self.day);
        if choice == Choice::Leave || !self.wallet.spend(stake) {
            self.state = State::Walking;
            return;
        }
        self.bets_left -= 1;
        let prize = choice.play(stake, roll);
        self.wallet.earn(prize);
        self.state = State::BetResult { prize };
    }

    /// Offers the next vehicle, if the level and the money allow it.
    fn visit_agency(&mut self) {
        let Some(vehicle) = Vehicle::next(self.vehicle) else {
            self.read(text::AGENCY_NOTHING_LEFT);
            return;
        };
        if self.level() < vehicle.level() {
            self.read(text::AGENCY_LOCKED);
        } else {
            // "No" starts highlighted, as at the bank.
            self.state = State::Shopping {
                vehicle,
                buy: false,
            };
        }
    }

    fn buy(&mut self, vehicle: Vehicle) {
        let paid = match vehicle.price(self.day) {
            Price::Pesos(pesos) => self.wallet.spend(pesos),
            Price::Dollars(dollars) => match self.dollars.checked_sub(dollars) {
                Some(left) => {
                    self.dollars = left;
                    true
                }
                None => false,
            },
        };
        if paid {
            self.vehicle = Some(vehicle);
            self.read(text::bought(vehicle));
        } else {
            self.read(text::AGENCY_TOO_POOR);
        }
    }

    fn talk_to_changer(&mut self) {
        if self.delivery.is_some() || self.dogs.is_some() {
            self.read(text::CHANGER_BUSY);
        } else if self.energy == 0 {
            self.read(text::CHANGER_TIRED);
        } else {
            self.energy -= 1;
            self.state = State::Hustling(Shift::new());
        }
    }

    /// Carries out the highlighted answer during a shift.
    fn play_shift(&mut self, mut shift: Shift, roll: u32) {
        if !shift.offering {
            if shift.pot == 0 {
                self.state = State::Walking;
            } else {
                self.pay(Job::Arbolito, shift.pot);
            }
        } else if shift.deal(street_deal_gain(self.day), roll) {
            self.state = State::Hustling(shift);
        } else {
            let fine = self.wallet.balance() / FINE_DIVISOR;
            self.street_losses = self.street_losses.saturating_add(fine);
            let paid = self.wallet.spend(fine);
            debug_assert!(paid, "a fraction of the balance is always affordable");
            self.state = State::Caught { fine };
        }
    }

    /// Drinks a mate to get one point of energy back, a few times a day.
    pub fn drink_mate(&mut self) {
        if self.state != State::Walking || self.step.is_some() {
            return;
        }
        let message = if self.mates_left == 0 {
            text::MATE_NONE
        } else if self.energy == DAILY_ENERGY {
            text::MATE_NOT_NEEDED
        } else {
            self.mates_left -= 1;
            self.energy += 1;
            if self.mates_left == 0 {
                text::MATE_LAST
            } else {
                text::MATE_GOOD
            }
        };
        self.read(message);
    }

    /// Shows the whole town, with today's cars and people.
    fn open_town(&mut self) {
        self.map = town();
        city::dress(&mut self.map, self.day);
    }

    /// Opens the east side of town once the two first jobs have been done.
    fn close_payment(&mut self) {
        let ready = self.errands_completed > 0 && self.flyer_rounds_completed > 0;
        if ready && !self.expanded {
            self.expanded = true;
            self.open_town();
            self.read(text::TOWN_OPENS);
        } else if self.expanded
            && !self.changer_open
            && self.deliveries_paid > 0
            && self.walks_paid > 0
        {
            self.changer_open = true;
            self.read(text::CHANGER_OPENS);
        } else {
            self.state = State::Walking;
        }
    }

    /// Collects the pay for delivered flyers, or hands out a new stack.
    fn visit_kiosk(&mut self) {
        if self.flyers.all_delivered() {
            self.flyers = Flyers::NotCarrying;
            self.flyer_rounds_completed += 1;
            self.pay(Job::Flyers, flyers_pay(self.day));
            return;
        }
        let message = match self.flyers {
            Flyers::Delivering { .. } => text::FLYERS_WAITING,
            Flyers::NotCarrying if self.energy == 0 => text::FLYERS_TIRED,
            Flyers::NotCarrying => {
                self.energy -= 1;
                self.flyers = Flyers::new_stack();
                text::FLYERS_OFFER
            }
        };
        self.read(message);
    }

    /// Talks to the neighbor, which may move the errand forward.
    fn talk_to_neighbor(&mut self) {
        let message = match self.errand {
            Errand::NotOffered => {
                self.errand = Errand::Accepted;
                text::neighbor_offer(self.task())
            }
            Errand::Accepted => text::NEIGHBOR_WAITING,
            Errand::Done => {
                self.get_paid();
                return;
            }
            Errand::Paid => text::NEIGHBOR_THANKS,
        };
        self.read(message);
    }

    fn get_paid(&mut self) {
        let pay = match self.task() {
            Task::Paperwork => errand_pay,
            Task::Bill | Task::Package | Task::Groceries => simple_errand_pay,
        };
        let pesos = pay(self.day, self.errands_completed);
        self.errands_completed += 1;
        self.errand = Errand::Paid;
        self.errand_paid_on = self.day;
        self.pay(Job::Errand, pesos);
    }

    fn pay(&mut self, job: Job, pesos: u64) {
        self.jobs_done += 1;
        self.wallet.earn(pesos);
        self.state = State::Payment { job, pesos };
    }

    /// A new day. Some time after paying, the neighbor needs help again.
    fn sleep(&mut self, (roll, events): (u32, u32)) {
        self.day += 1;
        self.energy = DAILY_ENERGY;
        self.mates_left = DAILY_MATES;
        self.bets_left = DAILY_BETS;
        self.delivery = None; // Yesterday's pizza is not going anywhere.
        self.dogs = None; // The owners picked their dogs up.
        self.errand = match self.errand {
            Errand::Paid if self.day >= self.errand_paid_on + DAYS_BETWEEN_ERRANDS => {
                Errand::NotOffered
            }
            Errand::Paid => Errand::Paid,
            unfinished @ (Errand::NotOffered | Errand::Accepted | Errand::Done) => unfinished,
        };
        self.gig = None; // Yesterday's offer is gone.
        self.call = self.phone.call(events, roll, self.expanded);
        // Day one is for learning; from then on someone is always lurking.
        self.passerby = Some(street::today(events, self.expanded));
        city::dress(&mut self.map, self.day);
        let previous_rate = self.dollar_rate;
        self.dollar_rate = dollar_rate(self.day, roll);
        self.phone_rate = self.phone.reading(self.dollar_rate, roll + events);
        self.state = State::NewDay { previous_rate };
    }

    /// Opens a dialog that goes back to walking.
    fn read(&mut self, message: &'static str) {
        self.state = State::Reading {
            message,
            then: Then::Walk,
        };
    }

    /// Where to draw the player, in tiles. Fractional while a step is in progress.
    pub fn visual_position(&self) -> (f32, f32) {
        let to = (self.player.column as f32, self.player.row as f32);
        match self.step {
            None => to,
            Some(Step { from, progress }) => {
                let from = (from.0 as f32, from.1 as f32);
                (
                    from.0 + (to.0 - from.0) * progress,
                    from.1 + (to.1 - from.1) * progress,
                )
            }
        }
    }

    /// The leashed dogs, each one a tile behind the one in front.
    pub fn followers(&self) -> Vec<Follower> {
        let Some(walk) = self.dogs else {
            return Vec::new();
        };
        let to_tiles = |(column, row): (usize, usize)| (column as f32, row as f32);
        walk.leashed()
            .enumerate()
            .map(|(place_in_line, dog)| {
                let end = to_tiles(self.trail[place_in_line]);
                let start = match self.step {
                    Some(_) => to_tiles(self.trail[place_in_line + 1]),
                    None => end,
                };
                let progress = self.step.map_or(1.0, |step| step.progress);
                let ahead = match place_in_line {
                    0 => self.player.column,
                    _ => self.trail[place_in_line - 1].0,
                };
                Follower {
                    dog,
                    position: (
                        start.0 + (end.0 - start.0) * progress,
                        start.1 + (end.1 - start.1) * progress,
                    ),
                    moving: start != end,
                    facing_left: (ahead as f32) < end.0,
                }
            })
            .collect()
    }

    /// Animation frame: 0 is standing, 1 and 2 are each foot forward.
    pub fn walk_frame(&self) -> usize {
        match self.step {
            Some(step) if step.progress < 0.5 => 1 + (self.steps_taken % 2) as usize,
            _ => 0,
        }
    }

    /// Moves the menu cursor during an encounter.
    pub fn navigate(&mut self, direction: Direction) {
        match &mut self.state {
            State::Hustling(shift) => shift.offering = !shift.offering,
            State::Shopping { buy, .. } | State::HouseOffer { buy } => *buy = !*buy,
            State::Accosted { risk, .. } => *risk = !*risk,
            State::Summary { again } => *again = !*again,
            State::Ringing { accept, .. } => *accept = !*accept,
            State::App { buy } | State::PhoneShop { buy } => *buy = !*buy,
            State::Betting(choice) => match direction {
                Direction::Up | Direction::Left => *choice = choice.previous(),
                Direction::Down | Direction::Right => *choice = choice.next(),
            },
            State::Intro { .. }
            | State::Caught { .. }
            | State::BetResult { .. }
            | State::Finale(_)
            | State::StreetDeal(_)
            | State::PhoneScreen
            | State::Walking
            | State::Reading { .. }
            | State::Payment { .. }
            | State::NewDay { .. } => {}
            State::Exchanging { buy } => *buy = !*buy, // Two answers: any arrow switches.
            State::Fighting(fight) => match (fight.phase, direction) {
                (Phase::Choosing, Direction::Up) => fight.cursor_up(),
                (Phase::Choosing, Direction::Down) => fight.cursor_down(),
                (Phase::Choosing, Direction::Left | Direction::Right) => {}
                (Phase::Report { .. }, _) => {}
            },
        }
    }

    /// Handles the confirm key. `rolls` are two random numbers from 0 to 99,
    /// used if confirming plays a turn or starts a new day.
    pub fn confirm(&mut self, rolls: (u32, u32)) {
        match &mut self.state {
            State::Intro { page } => {
                *page += 1;
                if *page == text::INTRO.len() {
                    self.state = State::Walking;
                }
            }
            State::Walking => {
                let ahead = self.player.next_tile(self.player.facing);
                if self.step.is_some() {
                    return;
                }
                if ahead == Some(NEIGHBOR) {
                    self.talk_to_neighbor();
                } else if self.changer_open && ahead == Some(CHANGER) {
                    self.talk_to_changer();
                }
            }
            State::Reading { then, .. } => match then {
                Then::Walk => self.state = State::Walking,
                Then::Fight => {
                    // The window only offers a fight while there is energy left.
                    self.energy -= 1;
                    self.state = State::Fighting(Encounter::new());
                }
                Then::Sleep => self.sleep(rolls),
            },
            State::Payment { .. } => self.close_payment(),
            State::NewDay { .. } => {
                self.state = match self.call.take() {
                    Some(place) => State::Ringing {
                        place,
                        accept: false,
                    },
                    None => State::Walking,
                };
            }
            State::Caught { .. } | State::PhoneScreen => self.state = State::Walking,
            State::Ringing { place, accept } => {
                self.gig = accept.then_some(*place);
                self.state = State::Walking;
            }
            State::App { buy } => {
                if *buy {
                    self.exchange_at(app_rate(self.dollar_rate));
                } else {
                    self.state = State::Walking;
                }
            }
            State::PhoneShop { buy: true } => self.buy_phone(),
            State::PhoneShop { buy: false } => self.state = State::Walking,
            State::Hustling(shift) => {
                let shift = *shift;
                self.play_shift(shift, rolls.0);
            }
            State::Exchanging { buy: true } => self.exchange_at(self.dollar_rate),
            State::Exchanging { buy: false } => self.state = State::Walking,
            State::Shopping { vehicle, buy: true } => {
                let vehicle = *vehicle;
                self.buy(vehicle);
            }
            State::Shopping { buy: false, .. } => self.state = State::Walking,
            State::Betting(choice) => {
                let choice = *choice;
                self.bet(choice, rolls.0);
            }
            State::BetResult { .. } => self.state = State::Walking,
            // "Keep walking" starts highlighted, so nobody loses a run by accident.
            State::Finale(_) => self.state = State::Summary { again: false },
            State::Summary { again: false } => self.state = State::Walking,
            State::Summary { again: true } => *self = Game::from_the_start(),
            State::Accosted { kind, risk } => {
                let (kind, risk) = (*kind, *risk);
                self.answer_passerby(kind, risk, rolls.0);
            }
            State::StreetDeal(_) => self.state = State::Walking,
            State::HouseOffer { buy: true } => self.buy_house(),
            State::HouseOffer { buy: false } => self.state = State::Walking,
            State::Fighting(fight) => match fight.phase {
                Phase::Choosing => fight.act(Action::ALL[fight.cursor], rolls.0, rolls.1),
                Phase::Report { .. } => match fight.result() {
                    None => fight.phase = Phase::Choosing,
                    Some(outcome) => self.finish_fight(outcome),
                },
            },
        }
    }

    fn finish_fight(&mut self, outcome: Outcome) {
        let message = match outcome {
            Outcome::Won => {
                self.errand = Errand::Done;
                text::WON
            }
            Outcome::Lost => text::LOST,
        };
        self.read(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::test_map;

    /// A game with the player standing just below the door.
    fn game_below_door() -> Game {
        let mut game = Game::new(test_map(), Player::new(3, 5));
        game.errand = Errand::Accepted;
        game
    }

    /// A game with the player just left of the neighbor.
    fn game_next_to_neighbor() -> Game {
        let mut game = Game::new(test_map(), Player::new(NEIGHBOR.0 - 1, NEIGHBOR.1));
        game.player.facing = Direction::Right;
        game
    }

    #[test]
    fn the_neighbor_blocks_the_way() {
        let mut game = game_next_to_neighbor();
        full_step(&mut game, Direction::Right);
        assert_eq!(game.player.position(), (NEIGHBOR.0 - 1, NEIGHBOR.1));
    }

    #[test]
    fn talking_to_the_neighbor_accepts_the_errand() {
        let mut game = game_next_to_neighbor();
        game.confirm(NO_ROLLS);
        assert_eq!(game.errand, Errand::Accepted);
        assert_eq!(game.wallet.balance(), 0);
    }

    #[test]
    fn a_stamped_errand_is_paid_only_once() {
        let mut game = game_next_to_neighbor();
        game.errand = Errand::Done;
        for _ in 0..4 {
            game.confirm(NO_ROLLS); // Talk, close, talk, close.
        }
        assert_eq!(game.errand, Errand::Paid);
        assert_eq!(game.wallet.balance(), errand_pay(1, 0));
    }

    /// Walks into home from below and closes both dialogs.
    fn sleep_one_night(game: &mut Game) {
        game.arrive_at(Place::Home);
        game.confirm(NO_ROLLS); // Go to sleep.
        game.confirm(NO_ROLLS); // Wake up.
    }

    #[test]
    fn the_neighbor_rests_a_day_before_asking_again() {
        let mut game = game_next_to_neighbor();
        game.errand = Errand::Done;
        game.confirm(NO_ROLLS); // Get paid.
        game.confirm(NO_ROLLS);
        sleep_one_night(&mut game);
        assert_eq!(game.day, 2);
        assert_eq!(game.errand, Errand::Paid);
        sleep_one_night(&mut game);
        assert_eq!(game.errand, Errand::NotOffered);
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn sleeping_keeps_an_unfinished_errand() {
        let mut game = game_next_to_neighbor();
        game.errand = Errand::Done;
        sleep_one_night(&mut game);
        assert_eq!(game.errand, Errand::Done);
    }

    #[test]
    fn pay_depends_on_the_day_and_on_the_errands_done() {
        let mut game = game_next_to_neighbor();
        game.day = 3;
        game.errands_completed = 4; // Paperwork again.
        game.errand = Errand::Done;
        game.confirm(NO_ROLLS);
        assert_eq!(
            game.state,
            State::Payment {
                job: Job::Errand,
                pesos: errand_pay(3, 4)
            }
        );
    }

    #[test]
    fn flyers_cost_energy_and_pay_after_both_doors() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Kiosk);
        assert_eq!(game.energy, DAILY_ENERGY - 1);
        game.arrive_at(Place::Bank);
        game.arrive_at(Place::Building);
        game.arrive_at(Place::Kiosk);
        assert_eq!(game.wallet.balance(), flyers_pay(1));
        assert_eq!(game.flyers, Flyers::NotCarrying);
    }

    #[test]
    fn without_energy_there_are_no_flyers_and_no_fight() {
        let mut game = game_below_door();
        game.energy = 0;
        game.arrive_at(Place::Kiosk);
        assert_eq!(game.flyers, Flyers::NotCarrying);
        game.state = State::Walking;
        full_step(&mut game, Direction::Up);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn each_try_at_the_window_costs_energy() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        game.confirm(NO_ROLLS);
        assert_eq!(game.energy, DAILY_ENERGY - 1);
    }

    #[test]
    fn sleeping_restores_energy() {
        let mut game = game_next_to_neighbor();
        game.energy = 0;
        sleep_one_night(&mut game);
        assert_eq!(game.energy, DAILY_ENERGY);
    }

    #[test]
    fn the_bank_sells_whole_dollars() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(3500);
        game.arrive_at(Place::Bank);
        game.navigate(Direction::Down); // Highlight "yes".
        game.confirm(NO_ROLLS);
        assert_eq!(game.dollars, 2);
        assert_eq!(game.wallet.balance(), 500);
        assert_eq!(game.dollar_rate, 1500);
    }

    #[test]
    fn confirming_right_away_buys_nothing() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(2500);
        game.arrive_at(Place::Bank);
        game.confirm(NO_ROLLS);
        assert_eq!(game.dollars, 0);
        assert_eq!(game.wallet.balance(), 2500);
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn the_bank_makes_no_offer_without_enough_pesos() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Bank);
        assert!(matches!(game.state, State::Reading { .. }));
    }

    #[test]
    fn the_intro_ends_after_its_last_page() {
        let mut game = game_next_to_neighbor();
        game.start_intro();
        for _ in 0..text::INTRO.len() {
            assert!(matches!(game.state, State::Intro { .. }));
            game.confirm(NO_ROLLS);
        }
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn the_hint_follows_the_errand() {
        let mut game = game_next_to_neighbor();
        assert_eq!(game.hint(), Hint::TalkToNeighbor);
        game.errand = Errand::Accepted;
        assert_eq!(game.hint(), Hint::GoToWindow);
        game.errand = Errand::Done;
        assert_eq!(game.hint(), Hint::CollectFromNeighbor);
        game.errand = Errand::Paid;
        assert_eq!(game.hint(), Hint::VisitKiosk);
        game.energy = 0;
        assert_eq!(game.hint(), Hint::DrinkMate);
        game.mates_left = 0;
        assert_eq!(game.hint(), Hint::Sleep);
    }

    #[test]
    fn the_town_opens_after_both_first_jobs() {
        let mut game = game_next_to_neighbor();
        game.errand = Errand::Done;
        game.confirm(NO_ROLLS); // Get paid for the errand.
        game.confirm(NO_ROLLS); // Close.
        assert!(!game.expanded);
        game.arrive_at(Place::Kiosk);
        game.arrive_at(Place::Bank);
        game.arrive_at(Place::Building);
        game.arrive_at(Place::Kiosk);
        game.confirm(NO_ROLLS);
        assert!(game.expanded);
        let mut today = town();
        city::dress(&mut today, game.day);
        assert_eq!(game.map, today);
    }

    #[test]
    fn a_pizza_delivered_with_the_last_step_is_paid() {
        let mut game = game_below_door();
        game.delivery = Some(Delivery {
            target: Place::PaperworkWindow,
            steps_left: 1,
        });
        full_step(&mut game, Direction::Up);
        assert_eq!(game.wallet.balance(), delivery_pay(1));
        assert_eq!(game.delivery, None);
    }

    #[test]
    fn a_cold_pizza_pays_nothing() {
        let mut game = game_below_door();
        game.delivery = Some(Delivery {
            target: Place::Bank,
            steps_left: 1,
        });
        full_step(&mut game, Direction::Right);
        assert_eq!(game.wallet.balance(), 0);
        assert_eq!(game.delivery, None);
    }

    #[test]
    fn taking_an_order_costs_energy() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Pizzeria);
        assert!(game.delivery.is_some());
        assert_eq!(game.energy, DAILY_ENERGY - 1);
    }

    #[test]
    fn a_whole_dog_walk_gets_paid() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Vet);
        assert_eq!(game.energy, DAILY_ENERGY - 1);
        for owner in DogWalk::new(0).owners() {
            game.arrive_at(owner);
        }
        let walk = game.dogs.as_mut().expect("the walk is on");
        let hideout = walk.loose.expect("one dog ran away");
        assert!(walk.catch(hideout));
        game.arrive_at(Place::Vet);
        assert_eq!(game.wallet.balance(), dog_walk_pay(1));
        assert_eq!(game.dogs, None);
    }

    #[test]
    fn stepping_on_the_runaway_dog_catches_it() {
        let mut game = game_below_door();
        let mut walk = DogWalk::new(0);
        walk.loose = Some((4, 5));
        game.dogs = Some(walk);
        full_step(&mut game, Direction::Right);
        assert_eq!(game.dogs.and_then(|walk| walk.loose), None);
    }

    #[test]
    fn no_pizza_while_walking_dogs() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Vet);
        game.arrive_at(Place::Pizzeria);
        assert_eq!(game.delivery, None);
    }

    #[test]
    fn a_picked_up_dog_follows_one_tile_behind() {
        let mut game = game_below_door();
        let mut walk = DogWalk::new(0);
        walk.pick_up(Place::Chalet);
        game.dogs = Some(walk);
        full_step(&mut game, Direction::Right);
        assert_eq!(game.followers()[0].position, (3.0, 5.0));
        game.walk(Direction::Right);
        game.update(STEP_SECONDS / 2.0);
        assert_eq!(game.followers()[0].position, (3.5, 5.0));
        assert!(game.followers()[0].moving);
    }

    #[test]
    fn only_two_mates_a_day_give_energy() {
        let mut game = game_next_to_neighbor();
        for _ in 0..3 {
            game.energy = 0;
            game.state = State::Walking;
            game.drink_mate();
        }
        assert_eq!(game.energy, 0);
        sleep_one_night(&mut game);
        assert_eq!(game.mates_left, DAILY_MATES);
    }

    #[test]
    fn a_mate_is_not_wasted_with_full_energy() {
        let mut game = game_next_to_neighbor();
        game.drink_mate();
        assert_eq!(game.mates_left, DAILY_MATES);
    }

    #[test]
    fn walking_away_from_a_shift_pays_the_pot() {
        let mut game = game_next_to_neighbor();
        game.state = State::Hustling(Shift::new());
        game.confirm((99, 0)); // Offer: safe.
        game.confirm(NO_ROLLS); // Walk away, highlighted after a deal.
        assert_eq!(game.wallet.balance(), street_deal_gain(1));
    }

    #[test]
    fn the_inspector_takes_a_quarter_of_the_pesos() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(1000);
        game.state = State::Hustling(Shift::new());
        game.confirm((0, 0));
        assert_eq!(game.state, State::Caught { fine: 250 });
        assert_eq!(game.wallet.balance(), 750);
    }

    #[test]
    fn the_changer_appears_after_a_pizza_and_a_dog_walk() {
        let mut game = game_next_to_neighbor();
        game.expanded = true;
        game.deliveries_paid = 1;
        game.walks_paid = 1;
        game.state = State::Payment {
            job: Job::Dogs,
            pesos: 1,
        };
        game.confirm(NO_ROLLS);
        assert!(game.changer_open);
    }

    #[test]
    fn a_bike_is_paid_in_pesos_and_makes_walking_faster() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(10_000);
        game.arrive_at(Place::Agency);
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.vehicle, Some(Vehicle::Bike));
        assert_eq!(game.wallet.balance(), 2_500);
        assert!(game.step_seconds() < STEP_SECONDS);
    }

    #[test]
    fn the_moto_waits_for_the_second_level() {
        let mut game = game_next_to_neighbor();
        game.vehicle = Some(Vehicle::Bike);
        game.arrive_at(Place::Agency);
        assert!(matches!(game.state, State::Reading { .. }));
    }

    #[test]
    fn the_car_is_paid_in_dollars() {
        let mut game = game_next_to_neighbor();
        game.vehicle = Some(Vehicle::Moto);
        game.expanded = true;
        game.changer_open = true;
        game.dollars = 45;
        game.arrive_at(Place::Agency);
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.vehicle, Some(Vehicle::Car));
        assert_eq!(game.dollars, 5);
    }

    #[test]
    fn each_level_shortcut_goes_one_up() {
        let mut game = game_next_to_neighbor();
        for level in [2, 3, 3] {
            game.cheat_next_level();
            assert_eq!(game.level(), level);
        }
    }

    #[test]
    fn a_winning_bet_pays_the_stake_back_many_times() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(bet_stake(1));
        game.arrive_at(Place::Quiniela);
        game.navigate(Direction::Down); // From "leave" to "head".
        game.confirm((0, 0));
        assert_eq!(game.wallet.balance(), 7 * bet_stake(1));
        assert_eq!(game.bets_left, DAILY_BETS - 1);
    }

    #[test]
    fn confirming_right_away_bets_nothing() {
        let mut game = game_next_to_neighbor();
        game.wallet.earn(bet_stake(1));
        game.arrive_at(Place::Quiniela);
        game.confirm(NO_ROLLS);
        assert_eq!(game.wallet.balance(), bet_stake(1));
        assert_eq!(game.bets_left, DAILY_BETS);
    }

    #[test]
    fn the_pizzeria_lends_a_bike_to_whoever_has_none() {
        let mut game = game_next_to_neighbor();
        assert_eq!(game.riding(), None);
        game.arrive_at(Place::Pizzeria);
        assert_eq!(game.riding(), Some(Vehicle::Bike));
        game.vehicle = Some(Vehicle::Moto);
        assert_eq!(game.riding(), Some(Vehicle::Moto));
    }

    #[test]
    fn buying_the_house_ends_the_story_according_to_the_day() {
        let mut game = game_next_to_neighbor();
        game.day = 20;
        game.dollars = HOUSE_PRICE_DOLLARS + 3;
        assert_eq!(game.hint(), Hint::BuyHouse);
        game.arrive_at(Place::Realty);
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Finale(Ending::Damp));
        assert_eq!(game.dollars, 3);
        assert!(game.owns_house);
        game.confirm(NO_ROLLS);
        assert!(matches!(game.state, State::Summary { .. }));
    }

    #[test]
    fn the_house_is_not_sold_short() {
        let mut game = game_next_to_neighbor();
        game.dollars = HOUSE_PRICE_DOLLARS - 1;
        game.arrive_at(Place::Realty);
        assert!(matches!(game.state, State::Reading { .. }));
    }

    #[test]
    fn a_simple_errand_costs_energy_and_pays_less() {
        let mut game = game_next_to_neighbor();
        game.errands_completed = 3; // Groceries.
        game.errand = Errand::Accepted;
        assert_eq!(game.hint(), Hint::BuyGroceries);
        game.arrive_at(Place::Market);
        assert_eq!(game.errand, Errand::Done);
        assert_eq!(game.energy, DAILY_ENERGY - 1);
        game.state = State::Walking;
        game.confirm(NO_ROLLS);
        assert_eq!(game.wallet.balance(), simple_errand_pay(1, 3));
    }

    #[test]
    fn an_errand_cannot_be_done_without_energy() {
        let mut game = game_next_to_neighbor();
        game.errands_completed = 1; // The bill.
        game.errand = Errand::Accepted;
        game.energy = 0;
        game.arrive_at(Place::Bank);
        assert_eq!(game.errand, Errand::Accepted);
    }

    #[test]
    fn walking_up_to_a_stranger_starts_the_meeting_once() {
        let mut game = Game::new(test_map(), Player::new(10, 10));
        game.passerby = Some(Passerby {
            kind: Stranger::CryptoSeller,
            at: (12, 10),
        });
        full_step(&mut game, Direction::Right);
        assert!(matches!(game.state, State::Accosted { .. }));
        game.confirm(NO_ROLLS); // "No" is highlighted.
        assert_eq!(game.state, State::Walking);
        assert_eq!(game.passerby, None);
    }

    #[test]
    fn the_snatcher_takes_pesos_but_not_dollars() {
        let mut game = Game::new(test_map(), Player::new(10, 10));
        game.wallet.earn(1000);
        game.dollars = 20;
        game.state = State::Accosted {
            kind: Stranger::Snatcher,
            risk: false,
        };
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::StreetDeal(Deal::Robbed(100)));
        assert_eq!(game.wallet.balance(), 900);
        assert_eq!(game.dollars, 20);
    }

    #[test]
    fn the_fixer_can_stamp_the_paperwork_without_a_fight() {
        let mut game = Game::new(test_map(), Player::new(10, 10));
        game.errand = Errand::Accepted;
        game.wallet.earn(street_stake(1));
        game.state = State::Accosted {
            kind: Stranger::Fixer,
            risk: true,
        };
        game.confirm(NO_ROLLS);
        assert_eq!(game.errand, Errand::Done);
        assert_eq!(game.energy, DAILY_ENERGY);
    }

    #[test]
    fn someone_waits_on_the_street_after_the_first_night() {
        let mut game = game_next_to_neighbor();
        assert_eq!(game.passerby, None);
        sleep_one_night(&mut game);
        assert!(game.passerby.is_some());
    }

    #[test]
    fn an_accepted_call_pays_at_its_door() {
        let mut game = game_next_to_neighbor();
        game.state = State::Ringing {
            place: Place::Agency,
            accept: false,
        };
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(
            game.hint(),
            Hint::DoGig {
                place: Place::Agency
            }
        );
        game.arrive_at(Place::Agency);
        assert_eq!(game.wallet.balance(), gig_pay(1));
        assert_eq!(game.gig, None);
        assert_eq!(game.energy, DAILY_ENERGY - 1);
    }

    #[test]
    fn the_phone_can_ring_after_waking_up() {
        let mut game = game_next_to_neighbor();
        game.arrive_at(Place::Home);
        game.confirm((0, 99)); // Go to sleep.
        game.confirm(NO_ROLLS); // Wake up.
        assert!(matches!(game.state, State::Ringing { .. }));
    }

    #[test]
    fn the_new_phone_buys_dollars_anywhere_for_a_fee() {
        let mut game = game_next_to_neighbor();
        game.wallet
            .earn(phone_price(1) + app_rate(game.dollar_rate));
        game.arrive_at(Place::Market);
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.phone, Phone::New);
        game.state = State::Walking;
        game.use_phone();
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.dollars, 1);
        assert_eq!(game.wallet.balance(), 0);
    }

    #[test]
    fn the_summary_counts_jobs_and_money_lost_on_the_street() {
        let mut game = game_next_to_neighbor();
        game.errand = Errand::Done;
        game.confirm(NO_ROLLS); // Get paid.
        game.state = State::Accosted {
            kind: Stranger::Snatcher,
            risk: false,
        };
        game.confirm(NO_ROLLS);
        assert_eq!(game.jobs_done, 1);
        assert_eq!(game.street_losses, errand_pay(1, 0) / 10);
    }

    #[test]
    fn after_the_ending_the_player_may_keep_walking() {
        let mut game = game_next_to_neighbor();
        game.state = State::Finale(Ending::Great);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Summary { again: false });
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn playing_again_starts_from_zero() {
        let mut game = game_next_to_neighbor();
        game.day = 9;
        game.owns_house = true;
        game.jobs_done = 12;
        game.state = State::Summary { again: false };
        game.navigate(Direction::Down);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Intro { page: 0 });
        assert_eq!((game.day, game.jobs_done, game.owns_house), (1, 0, false));
    }

    #[test]
    fn the_window_ignores_you_without_an_errand() {
        let mut game = game_below_door();
        game.errand = Errand::NotOffered;
        full_step(&mut game, Direction::Up);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Walking);
    }

    /// Walks one whole step.
    fn full_step(game: &mut Game, direction: Direction) {
        game.walk(direction);
        game.update(STEP_SECONDS);
    }

    const READING: State = State::Reading {
        message: text::DOOR_GREETING,
        then: Then::Fight,
    };

    const NO_ROLLS: (u32, u32) = (0, 0);

    #[test]
    fn the_door_dialog_opens_only_on_arrival() {
        let mut game = game_below_door();
        game.walk(Direction::Up);
        game.update(STEP_SECONDS / 2.0);
        assert_eq!(game.state, State::Walking);
        game.update(STEP_SECONDS / 2.0);
        assert_eq!(game.state, READING);
    }

    #[test]
    fn the_player_is_drawn_between_tiles_during_a_step() {
        let mut game = game_below_door();
        game.walk(Direction::Right);
        game.update(STEP_SECONDS / 2.0);
        assert_eq!(game.visual_position(), (3.5, 5.0));
    }

    #[test]
    fn a_new_step_cannot_start_before_the_current_one_ends() {
        let mut game = game_below_door();
        game.walk(Direction::Right);
        game.walk(Direction::Right);
        assert_eq!(game.player.position(), (4, 5));
    }

    #[test]
    fn feet_alternate_between_steps() {
        let mut game = game_below_door();
        game.walk(Direction::Right);
        let first = game.walk_frame();
        game.update(STEP_SECONDS);
        assert_eq!(game.walk_frame(), 0);
        game.walk(Direction::Right);
        assert_ne!(game.walk_frame(), first);
    }

    #[test]
    fn cannot_walk_while_reading() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        full_step(&mut game, Direction::Down);
        assert_eq!(game.player.position(), (3, 4));
    }

    #[test]
    fn confirm_closes_the_dialog_and_allows_walking() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        game.state = State::Reading {
            message: text::DOOR_DONE,
            then: Then::Walk,
        };
        game.confirm(NO_ROLLS);
        full_step(&mut game, Direction::Down);
        assert_eq!(game.state, State::Walking);
        assert_eq!(game.player.position(), (3, 5));
    }

    #[test]
    fn bumping_a_wall_from_a_door_does_not_reopen_the_dialog() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        game.state = State::Walking;
        full_step(&mut game, Direction::Up); // There is a wall above the door.
        assert_eq!(game.state, State::Walking);
    }

    #[test]
    fn closing_the_greeting_starts_the_fight() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        game.confirm(NO_ROLLS);
        assert_eq!(game.state, State::Fighting(Encounter::new()));
    }

    #[test]
    fn winning_marks_the_paperwork_as_done() {
        let mut game = game_below_door();
        let mut fight = Encounter::new();
        fight.paperwork = 1;
        fight.cursor = 1; // Rebusque never fails.
        game.state = State::Fighting(fight);
        game.confirm(NO_ROLLS); // Play the turn.
        game.confirm(NO_ROLLS); // Close the report.
        game.confirm(NO_ROLLS); // Close the victory message.
        assert_eq!(game.state, State::Walking);
        full_step(&mut game, Direction::Up);
        assert_eq!(
            game.state,
            State::Reading {
                message: text::DOOR_DONE,
                then: Then::Walk
            }
        );
    }
}
