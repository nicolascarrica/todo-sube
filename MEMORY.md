# MEMORY.md

Living project memory. The agent reads this at the start of every session and updates it at the end. Keep it short and current.

## Vision

A Game Boy Advance–style RPG about trying to get ahead in Argentina. The player explores a top-down map, faces everyday situations and archetypal characters in turn-based "battles", collects everyday objects that act as their "team", and survives economic stages where the rules keep changing. Tone: humor and satire.

## Design decisions

- **2026-12-03** — Working title: **Todo Sube** (inflation + SUBE card pun). Possible edition joke later: "Versión Blue" / "Versión Oficial".
- **2026-12-03** — Visual style (replaces the earlier 4-color green Game Boy one): Game Boy Advance look, full color, 240×160 screen, top-down map, turn-based encounters. Art comes from a third-party pack (Nicolas does not draw); pack chosen: Kenney RPG Urban Pack.
- **2026-12-03** — Theme: satire of Argentine economic life. Original content only; inspired by the feeling of "Remando en Dulce de Leche" but not copying it, and not a board game.
- **2026-12-03** — Protagonist: a young person from a small town who just finished high school and has to get ahead.
- **2026-12-03** — Multiple endings / routes, chosen by the player's dream:
  - Own house (savings route) ← **first version implements only this one**
  - Own business (entrepreneur route) — later
  - President (political route) — later
- **2026-12-03** — Levels are "stages" of the country, and each stage changes the rules:
  - Stage 1: moderate inflation (money loses a bit of value each day)
  - Stage 2: currency controls (official shop vs parallel shop with different prices)
  - Stage 3: hyperinflation (prices change while you walk)
- **2026-12-03** — Encounters are against situations and invented archetypes (endless paperwork, exploitative boss, crypto-course seller, local fixer). Player abilities include things like Patience, Smooth Talk, Contacts, Hustle. Never real people.
- **2026-12-03** — The "collection" is everyday objects. Each object has a benefit and a funny drawback:

| Object | Benefit | Drawback |
|---|---|---|
| Thermos (termo) | Restores Patience mid-encounter | Gets colder with use, heals less |
| Grandpa's car | Fast travel between zones | Breaks down sometimes; mechanic costs rise with inflation |
| Joint (porrito) | Lowers stress after a hard encounter | Makes you "slow" for a few turns, attacks miss more |
| Headphones | Annoying NPCs can't stop you on the map | You miss important calls, offers, or notices |
| Dollars under the mattress | Your savings ignore inflation | A thief on the map can take everything |
| Mom's tupperware | Full heal once per stage | If you don't return it, mom stops sending food |
| Grandma's slipper | Strong attack that scares off annoying NPCs | Only works if grandma is nearby |
| SUBE card | Cheap travel on the map | Sometimes runs out of balance when you need it |
| Cracked-screen phone | Shows info (prices, today's dollar rate) | Sometimes misreads and misleads you |
| ID photocopy | Unlocks paperwork | They always ask for "one more" |

  Note: the joint may get the game rated 18+ or rejected by family-oriented web portals. itch.io is fine. Decide before submitting to portals.

- **2026-12-03** — Money from paperwork (Nicolas's idea): the player earns because someone hired them to do the paperwork for them (errand / informal "gestor" job), not for doing their own. Flow: accept errand → win the encounter → get paid.

- **2026-12-03** — Economy (replaces "prices outrun pay"): the house costs a fixed US$100; pay and prices follow 8% daily inflation in pesos; dollars (bought at the bank) keep value; each completed errand raises pay by 10% up to triple; days pass only when sleeping at home. No game over: ending depends on the day (≤15 great, ≤25 damp house, later for the grandchildren). Currency controls come later as stage 2.

- **2026-12-04** — Direction (Nicolas): the experience of struggling in Argentina where everything conspires against you, in this simple game (original content only). Each day has energy for 2 activities; sleeping restores it. Second job: flyers for the kiosk (bank + apartment building, no fight). Each paperwork try or flyer stack costs 1 energy. Explain things to him one at a time, in plain words (he felt lost with a long table plus questions).

- **2026-12-04** — Dollar (Nicolas): goes up or down each day, never below $1400. Implemented as the inflation trend ±15% from a roll passed in on sleeping; starts at $1500. Pay and yerba scaled ×1.5 to keep balance (errand $7500, flyers $3000, yerba $1500).

- **2026-12-04** — Next missions (Nicolas): bike delivery for a pizzeria (limited steps before it gets cold) and dog walking for a vet (collect dogs, sometimes one escapes). They appear when the map grows, after the player completes the first two missions (errand and flyers). Rejected: queueing for a retiree. He also wants more things in the city, and the game must explain what to do.

- **2026-12-05** — Requested by Nicolas: a shady high-paying job (street dollar changer, "arbolito", preferred over selling substances because of portal ratings; risk of an inspector); buyable bike / motorbike / car that make everything faster, each appearing at a different level; a richer map like `assets/Sample.png` (Kenney's example town).

- **2026-12-05** — Vehicles (Nicolas): bike and motorbike paid in pesos ("normal in the country"), car in dollars. F1 must advance one level per press.

- **2026-12-05** — The vehicle shop sign says VEHÍCULOS. Nicolas asked for a betting place: quiniela with game money only (note: simulated gambling may affect age ratings on web portals; check before submitting).

- **2026-12-05** — Balance after the first playthrough: neighbor rotates four tasks (paperwork, bill, parcel, groceries at the new supermarket) with a day off between; non-fight ones cost 1 energy and pay 60%; fame +5% up to +50%; house now US$150; endings ≤16 great, ≤24 damp (simulated good play without the arbolito: 15 days; needs a new playthrough).

- **2026-12-05** — Map rule (Nicolas): never remove existing places such as the plazas to fit new buildings; grow the map instead (now 46×24, supermarket and real estate office in the new south block).

## Tech

- Rust stable + `macroquad`. Desktop (Windows) for dev, WebAssembly for release.
- Project folder: outside OneDrive (OneDrive slows down builds and locks files in `target/`).

## Assets and licenses

- `assets/`: "RPG Urban Pack" 1.0 by Kenney (www.kenney.nl), CC0 (see `assets/License.txt`). Commercial use allowed, credit optional. Added 2026-12-03.

- `assets/dog/`: "Dog Spritesheets" by Jason of GDN, CC0 (https://opengameart.org/content/dog-spritesheets; license text pasted by Nicolas 2026-12-05). Commercial use allowed. Brown, black, white; 96×80, 16×16 frames; row 3 is sitting.

- `assets/bicycle/bike.png`: bike, 64×16 (down, up, left, right), generated by Nicolas with ChatGPT on 2026-12-05. No third-party license; disclose AI-generated art where a store asks (itch.io does).

- `assets/bike/moto.png`: motorbike, four 24×16 frames, shrunk from `moto_sprite_sheet.png`, generated by Nicolas with ChatGPT on 2026-12-05 (same AI-art disclosure). Only `moto.png` and `bike.png` are used.

- `web/mq_js_bundle.js`: loader shipped with macroquad 0.4.16 (MIT or Apache-2.0). Replace it when upgrading macroquad.

## Current status

- Rust stable 1.100.1; `macroquad` 0.4.16. Repo on GitHub (Nicolas pushes). `README.md` (English) with screenshots in `docs/`; keep it in sync.
- Logic (no macroquad, unit tested): `economy.rs`, `flyers.rs`, `tile.rs` (`Tile` with `Facade`, `Place`, `Prop`), `map.rs` (46×24 town drawn as text, legend there; `test_map` for tests), `player.rs`, `game.rs` (states, step movement, neighbor at (7,5), start (4,5)), `camera.rs`, `encounter.rs`, `errand.rs`, `wallet.rs`. `text.rs` holds player-facing strings.
- Known trap: macroquad text turned into black squares when its glyph atlas grew mid-game; fixed with `ui::preload_letters` (add any new special character there).
- Drawing: `render.rs` (240×160 canvas, Kenney sheet 27 columns, world camera + fixed screen camera, row-by-row depth, autotiled buildings/lawns/water).
- Encounter: paperwork clerk, Patience 20 vs Paperwork 24; Chamuyo (60%, 8), Rebusque (4), Contacto (12, once), Respirar (+4), Termo (+10, +6, +2, then cold; resets each fight). Balance not yet tuned with player feedback.
- Errand: neighbor rotates four tasks (`errand.rs`), pays when you return, asks again after a day off.
- Protagonist choice (boy / girl / selectable) undecided.
- Nicolas usually asks the agent to write the code and explain it. Interview practice pending: why randomness is passed into `act`, why logic is testable (no macroquad dependency), why `Action::ALL` is not checked by the compiler.

- Interface: `ui.rs` (canvas is 480×320, twice the game size, so text is half as big and crisp; panels for day/energy and money; Argentine thousands). Done 2026-12-05. He wants it as professional as possible.

## Next steps

Done so far: economy, errand, flyers, pizza, dog walk, arbolito, quiniela, vehicles, house and ending, city with 3 levels, interface.

First full playthrough without shortcuts (Nicolas, 2026-12-05): house bought on **day 7**. His feedback: the neighbor's errand every day made it too easy; wanted varied tasks, sound, a city that changes daily, a cell phone, and people on the street who try to get your money.

All of that was added on 2026-12-05 and was **playtested OK (2026-12-23)**: rotating errands; `street.rs` (crypto seller, fixer, snatcher who only takes pesos; one a day from day 2); `phone.rs` (P; cracked phone misreads the dollar 1 in 4 mornings; new phone sold at the supermarket buys dollars with a 5% fee; calls offer a job for the day); `city.rs` (parked cars and bystanders change daily); `sound.rs` + `speaker.rs` (square-wave effects and a loop composed in code, no sound files; S mutes). The macroquad `audio` feature was turned on for this.

Debug keys: F1 level, F2 money, F3 energy, F4 stranger ahead, F5 phone call, F6 ending.

Playtest feedback (2026-12-05), fixed: dogs now come from three of five homes that rotate (never the bank; new PH, DÚPLEX and CASITA in the south east), six runaway hideouts, crypto seller pays 35% (x3).

**Publishing plan (Nicolas agreed 2026-12-05):** close the game with a good ending, publish on itch.io (Spanish, pay what you want), gather opinions, then decide about CrazyGames for ad revenue (needs English, PEGI 12, their SDK after being selected; the quiniela and the arbolito may be a problem).

itch.io: username **pati17** (account created 2026-12-23; **published 2026-12-23 at https://pati17.itch.io/todo-sube**, HTML5 embed 960×640, free with optional tip, cover in `docs/cover.png`). Price: free with optional tip (pay what you want, no minimum), decided 2026-12-23. Page copy is in `docs/itch-page.md`. Upload `dist/todo-sube-web.zip` as an HTML project (built 2026-12-23).

Web build works (`build-web.ps1`); Nicolas confirmed it runs in the browser with music (2026-12-05).

Next:
1. (Done 2026-12-05) Final screen, summary (days, jobs, pesos lost on the street) and "play again".
2. (Done) Playtest of the 2026-12-05 additions went well (Nicolas, confirmed 2026-12-23); balance stays as is.
3. (Done 2026-12-23) itch.io page published, AI art disclosed.
4. Share the link, gather opinions (comments on the page), then decide about CrazyGames. <- current step
5. Better cover (new screenshot with bike/car/encounter).

Started 2026-12-24: **touch controls** for phones (arrows, A, phone, mate; mute can wait). Done: buttons drawn and wired (`input.rs`, `ui::draw_touch_buttons`); they appear after the first touch, in debug the mouse counts as a finger. Next: Nicolas tests on a real phone (also check that sound starts), then upload the new zip and mark the itch page as mobile friendly. Later ideas: itch.io "Made with" and controls text, devlog, share, README GIF, interview answer on splitting `game.rs`.

## Open questions

- (Resolved 2026-12-23) "Todo Sube" name checked by Nicolas on itch.io and Google: no other game uses it.
- How does the player get new objects (find, buy, win from encounters)?
- How do stages advance (time, story events, money)?

## Parked ideas

- **Mitos del Sur**: Pokémon-like RPG with creatures from Argentine folklore. Paused; possible second game.
