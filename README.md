# Todo Sube

A top-down RPG in the style of the Game Boy Advance era that satirizes everyday economic life in Argentina: endless paperwork, inflation and rules that keep changing. Written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

The title is a pun: "todo sube" means "everything goes up", and SUBE is also the name of a public transport card.

> **Play it in your browser: [pati17.itch.io/todo-sube](https://pati17.itch.io/todo-sube)** (free). The in-game text is in Rioplatense Spanish.

| The neighborhood | An encounter |
|---|---|
| ![Town with houses, lawns and a pond](docs/town.png) | ![Turn-based encounter against a clerk](docs/encounter.png) |

## What you can do today

- Read a short intro, and follow the hint at the bottom of the screen that says what to do next.
- Walk around a neighborhood with a plaza, avenues, a kiosk, a bank and your home, with a camera that follows you.
- Talk to a neighbor who has errands for you, a different one each time and not every day: paperwork, a bill at the bank, a parcel or the shopping.
- Step into the door of "Ventanilla 3" and face the clerk in a turn-based encounter.
- Win by getting the paperwork done before you run out of patience, then go back and get paid.
- Hand out flyers for the kiosk: safer than paperwork, but it pays less.
- Turn your pesos into dollars at the bank before inflation eats them. The dollar goes up and down every day.
- Do both jobs once and the east side of town opens, with a pizzeria: ride the delivery before the pizza goes cold.
- Walk dogs for the vet: pick up three from different homes each time, let them follow you around, and fetch the one that runs away.
- Do the pizza and the dog walk once and a shady job appears: changing money on the street. The more deals, the bigger the pot and the risk of an inspector.
- Buy a bike and then a motorbike (in pesos), and finally a car (in dollars) at the vehicle shop, one per level. They make you faster and give pizzas more time.
- Save US$150 and buy your house at the real estate office. The ending depends on how many days it took, and a summary of your run lets you play again.
- Bet at the quiniela, up to three times a day. The house has the edge.
- Drink mate (M) to get energy back, up to twice a day.
- Watch out on the street: a crypto seller, a "fixer" and a snatcher who only takes pesos.
- Check your phone (P). The cheap cracked one sometimes misreads the dollar; a new one from the supermarket buys dollars from anywhere. Either may ring with a job for the day.
- See the town change: parked cars and passers-by are different every day.
- Hear it: chiptune effects and music generated in code (S mutes).
- You have energy for two activities a day. Sleep at home to start a new day, with higher prices and pay.

| Action | Effect |
|---|---|
| Chamuyo (smooth talk) | Strong, but may fail |
| Rebusque (hustle) | Weak, never fails |
| Contacto (a contact) | Very strong, once per encounter |
| Respirar hondo (deep breath) | Recovers a little patience |
| Termo (thermos) | Recovers a lot at first, less each time as it gets colder |

## Controls

| Key | Action |
|---|---|
| Arrow keys | Walk, move through menus |
| M | Drink mate |
| P | Phone |
| S | Sound on and off |
| Z, Enter or Space | Talk to who you are facing, confirm, close dialogs |

On a phone or tablet, buttons for the arrows, Z, P and M appear after the first touch.

Debug builds (`cargo run`) also have test shortcuts: F1 goes up one level, F2 gives pesos and dollars, F3 refills energy, F4 puts a stranger ahead, F5 makes the phone ring, F6 jumps to the ending.

## Run it

You need [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/nicolascarrica/todo-sube.git
cd todo-sube
cargo run
```

Run the tests with `cargo test`.

### In the browser

```powershell
rustup target add wasm32-unknown-unknown   # once
./build-web.ps1
```

This leaves the page in `dist/web` and a zip for itch.io in `dist/todo-sube-web.zip`. To try it locally, serve `dist/web` with any static web server (opening the file directly does not work).

## Code layout

Game rules do not depend on macroquad, so they are unit tested without opening a window.

| File | Contents |
|---|---|
| `src/tile.rs`, `src/map.rs` | Terrain types and the neighborhood, drawn as text |
| `src/camera.rs` | Which part of the map is on screen |
| `src/player.rs` | Position, facing and collisions |
| `src/game.rs` | Game states and step-by-step movement |
| `src/encounter.rs` | Turn-based encounter rules; random rolls are passed in |
| `src/errand.rs`, `src/flyers.rs`, `src/delivery.rs`, `src/dogs.rs`, `src/arbolito.rs`, `src/vehicle.rs`, `src/quiniela.rs` | The paid jobs |
| `src/economy.rs`, `src/wallet.rs` | Inflation rules and the player's money |
| `src/street.rs`, `src/phone.rs`, `src/city.rs` | People on the street, the cell phone and the daily changes in town |
| `src/sound.rs`, `src/speaker.rs` | Sounds composed as notes and turned into WAV data, and their playback |
| `src/text.rs` | Player-facing strings |
| `src/render.rs`, `src/ui.rs` | World drawing (with automatic building and lawn edges) and the interface |
| `src/main.rs` | Input and game loop |

## Planned

- Crisis events that change the rules, and more things to buy.
- More encounters and everyday objects, each with a benefit and a drawback.
- Interiors and more neighborhoods.
- Publishing the browser build.

## Credits

Art: [RPG Urban Pack](https://kenney.nl/assets/rpg-urban-pack) by [Kenney](https://www.kenney.nl), released under CC0.

Dog: [Dog Spritesheets](https://opengameart.org/content/dog-spritesheets) by Jason of GDN, released under CC0.
