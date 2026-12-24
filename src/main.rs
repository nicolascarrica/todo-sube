mod arbolito;
mod camera;
mod city;
mod delivery;
mod dogs;
// Temporary allow: yerba is not sold yet.
#[allow(dead_code)]
mod economy;
mod encounter;
mod errand;
mod flyers;
mod game;
// Temporary allow: touch buttons are not wired to the game yet.
#[allow(dead_code)]
mod input;
mod map;
mod phone;
mod player;
mod quiniela;
mod render;
mod sound;
mod speaker;
mod street;
mod text;
mod tile;
mod ui;
mod vehicle;
mod wallet;

use game::{Game, Job, State};
use macroquad::prelude::*;
use macroquad::rand;
use player::Direction;
use render::{DogSheet, TileSheet, WheelSheets, GAME_HEIGHT, GAME_WIDTH};
use speaker::Speaker;

/// How many times bigger than the virtual screen the window starts.
const INITIAL_SCALE: f32 = 4.0;

/// Whether the player pressed a key that confirms or closes something.
fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}

const ARROWS: [(KeyCode, Direction); 4] = [
    (KeyCode::Up, Direction::Up),
    (KeyCode::Down, Direction::Down),
    (KeyCode::Left, Direction::Left),
    (KeyCode::Right, Direction::Right),
];

/// The arrow key pressed during this frame, if any.
fn pressed_arrow() -> Option<Direction> {
    ARROWS
        .iter()
        .find(|(key, _)| is_key_pressed(*key))
        .map(|(_, direction)| *direction)
}

/// The arrow key being used to walk. A new press wins over held keys.
fn direction_input() -> Option<Direction> {
    pressed_arrow().or_else(|| {
        ARROWS
            .iter()
            .find(|(key, _)| is_key_down(*key))
            .map(|(_, direction)| *direction)
    })
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Todo Sube".to_owned(),
        window_width: (GAME_WIDTH * INITIAL_SCALE) as i32,
        window_height: (GAME_HEIGHT * INITIAL_SCALE) as i32,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::from_the_start();
    ui::preload_letters();
    let sheet = TileSheet::load();
    let dog_sheet = DogSheet::load();
    let wheels = WheelSheets::load();
    rand::srand(macroquad::miniquad::date::now() as u64);

    // Off-screen canvas where the whole game is drawn, then scaled to the window.
    let canvas = render_target(
        (GAME_WIDTH * ui::CANVAS_SCALE) as u32,
        (GAME_HEIGHT * ui::CANVAS_SCALE) as u32,
    );
    canvas.texture.set_filter(FilterMode::Nearest); // Keep pixels sharp when scaling.

    let mut speaker = Speaker::new().await;

    loop {
        let before = game.state;
        game.update(get_frame_time());
        if let Some(direction) = direction_input() {
            game.walk(direction);
        }
        // Menus react to new presses only, not to held keys.
        if let Some(direction) = pressed_arrow() {
            game.navigate(direction);
        }
        if is_key_pressed(KeyCode::M) {
            game.drink_mate();
        }
        if is_key_pressed(KeyCode::P) {
            game.use_phone();
        }
        if confirm_pressed() {
            game.confirm((rand::gen_range(0, 100), rand::gen_range(0, 100)));
        }

        if let Some(cue) = sound::cue(&before, &game.state) {
            speaker.play(cue);
        }
        if is_key_pressed(KeyCode::S) {
            speaker.toggle();
        }

        // Shortcuts to test later parts of the game. Not in release builds.
        #[cfg(debug_assertions)]
        {
            if is_key_pressed(KeyCode::F1) {
                game.cheat_next_level();
            }
            if is_key_pressed(KeyCode::F2) {
                game.cheat_money();
            }
            if is_key_pressed(KeyCode::F3) {
                game.cheat_energy();
            }
            if is_key_pressed(KeyCode::F4) {
                game.cheat_stranger();
            }
            if is_key_pressed(KeyCode::F5) {
                game.cheat_call();
            }
            if is_key_pressed(KeyCode::F6) {
                game.cheat_ending();
            }
        }

        // 1. Draw the world onto the canvas, in game pixels, following the player.
        let position = game.visual_position();
        set_camera(&render::world_camera(&canvas, position));
        clear_background(BLACK);
        sheet.draw_world(&game, &dog_sheet, &wheels, get_time());

        // 2. Draw what stays fixed on screen: money, dialogs and encounters.
        set_camera(&render::screen_camera(&canvas, 0.0, 0.0));
        ui::draw_status(
            game.day,
            game.wallet.balance(),
            game.dollars,
            game.energy,
            game::DAILY_ENERGY,
        );
        match game.state {
            State::Walking => ui::draw_hint(&text::hint(game.hint())),
            State::Intro { page } => ui::draw_dialog(text::INTRO[page]),
            State::Reading { message, .. } => ui::draw_dialog(message),
            State::Payment { job, pesos } => {
                let message = match job {
                    Job::Errand => text::neighbor_pays(pesos),
                    Job::Flyers => text::kiosk_pays(pesos),
                    Job::Delivery => text::customer_pays(pesos),
                    Job::Dogs => text::vet_pays(pesos),
                    Job::Arbolito => text::changer_pays(pesos),
                    Job::Gig => text::gig_pays(pesos),
                };
                ui::draw_dialog(&message);
            }
            State::NewDay { previous_rate } => {
                ui::draw_dialog(&text::new_day(previous_rate, game.phone_rate));
            }
            State::Hustling(shift) => {
                ui::draw_dialog(&text::shift(shift.pot, shift.risk(), shift.offering));
            }
            State::Shopping { vehicle, buy } => {
                ui::draw_dialog(&text::offer(vehicle, vehicle.price(game.day), buy));
            }
            State::HouseOffer { buy } => ui::draw_dialog(&text::house_offer(buy)),
            State::Finale(ending) => ui::draw_ending(&text::finale(ending, game.day)),
            State::Summary { again } => ui::draw_ending(&text::summary(
                game.day,
                game.jobs_done,
                game.street_losses,
                again,
            )),
            State::Betting(choice) => {
                ui::draw_dialog(&text::betting(economy::bet_stake(game.day), choice));
            }
            State::BetResult { prize } => ui::draw_dialog(&text::bet_result(prize)),
            State::Caught { fine } => ui::draw_dialog(&text::caught(fine)),
            State::Accosted { kind, risk } => {
                let stake = economy::street_stake(game.day);
                ui::draw_dialog(&text::accosted(kind, stake, risk));
            }
            State::StreetDeal(deal) => ui::draw_dialog(&text::street_deal(deal)),
            State::Ringing { place, accept } => ui::draw_dialog(&text::ringing(place, accept)),
            State::PhoneScreen => {
                ui::draw_dialog(&text::phone_screen(game.day, game.phone_rate, game.gig));
            }
            State::App { buy } => {
                let rate = economy::app_rate(game.dollar_rate);
                let (dollars, _) = economy::buy_dollars(game.wallet.balance(), rate);
                ui::draw_dialog(&text::app(rate, dollars, buy));
            }
            State::PhoneShop { buy } => {
                ui::draw_dialog(&text::phone_offer(economy::phone_price(game.day), buy));
            }
            State::Exchanging { buy } => {
                let rate = game.dollar_rate;
                let (dollars, _) = economy::buy_dollars(game.wallet.balance(), rate);
                ui::draw_dialog(&text::bank_offer(rate, dollars, buy));
            }
            State::Fighting(fight) => sheet.draw_encounter(&fight),
        }

        // 3. Draw the canvas onto the window, scaled up.
        set_default_camera();
        clear_background(BLACK);
        render::draw_to_window(&canvas.texture);

        next_frame().await;
    }
}
