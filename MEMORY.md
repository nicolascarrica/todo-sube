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

## Tech

- Rust stable + `macroquad`. Desktop (Windows) for dev, WebAssembly for release.
- Project folder: outside OneDrive (OneDrive slows down builds and locks files in `target/`).

## Assets and licenses

- `assets/`: "RPG Urban Pack" 1.0 by Kenney (www.kenney.nl), CC0 (see `assets/License.txt`). Commercial use allowed, credit optional. Added 2026-12-03.

## Current status

- Rust stable 1.100.1 is the default toolchain; `macroquad` 0.4.16.
- Logic (no macroquad, unit tested): `tile.rs`, `map.rs` (15×10 hardcoded neighborhood), `player.rs` (position in tiles + `facing`), `game.rs` (`State`: Walking / Reading, handled with exhaustive `match`, no `_`). `text.rs` holds player-facing strings.
- Drawing: `render.rs` (240×160 canvas scaled by a whole number, Kenney sheet `tilemap_packed.png`, 27 columns, embedded with `include_bytes!`, animated waves, dialog box). `main.rs` has input and the loop.
- Smooth walking (0.22 s per tile, hold a key to keep going, 2 leg frames) lives in `game.rs` (`Step`, `update`). `render.rs` picks building, lawn and pond edges from neighboring tiles. `Tile::Tree` surrounds the map.
- First encounter in `encounter.rs` (pure logic, rolls passed in): paperwork clerk, Patience 20 vs Paperwork 24; actions Chamuyo (60%, 8), Rebusque (4), Contacto (12, once), Respirar (+4), Termo (+10, +6, +2, then cold and costs no turn; resets each fight; committed). Door greeting starts it; winning marks the paperwork done, losing allows retry. Balance untested by a player. Committed at Nicolas's request (2026-12-03).
- Door opens a dialog; Z, Enter or Space closes it.
- Protagonist choice (boy / girl / selectable) not decided; using the first Kenney character.
- Kenney art and smooth walking approved by Nicolas and committed. Previous text sprites were replaced (copy in `target/backup/`).
- Nicolas often asks the agent to write the code and explain it. Concept to revisit: logic is testable because it does not depend on macroquad.

- Repo pushed to GitHub by Nicolas (2026-12-03). `README.md` (English) added with screenshots in `docs/`; keep it in sync with features.

## Next steps

1. (done) Movement and houses approved.
2. Tune encounter balance with Nicolas's feedback; then juice (animated bars, shake, transition), the thermos item or money and inflation.
3. Bigger map with a camera, more props.

- Interview practice: Nicolas is not yet sure why randomness is passed into `act`, or why `Action::ALL` is not checked by the compiler. Revisit.

- Money circuit done and committed: `wallet.rs`, `errand.rs` (`Errand` stages), neighbor at tile (8,4) who blocks and is talked to with Z while facing her, pays $5000 once after the window is won; balance shown top-left. Without an errand the window refuses. Next: tidy up the town layout (Nicolas asked), then inflation (days pass, prices rise, a kiosk sells yerba to refill the thermos).

## Open questions

- Check that "Todo Sube" isn't already used by another game (itch.io / Google).
- Exact win condition for the house route (how much money, by when?).
- How does the player get new objects (find, buy, win from encounters)?
- How do stages advance (time, story events, money)?

## Parked ideas

- **Mitos del Sur**: Pokémon-like RPG with creatures from Argentine folklore. Paused; possible second game.
