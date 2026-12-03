# MEMORY.md

Living project memory. The agent reads this at the start of every session and updates it at the end. Keep it short and current.

## Vision

A Game Boy–style RPG about trying to get ahead in Argentina. The player explores a top-down map, faces everyday situations and archetypal characters in turn-based "battles", collects everyday objects that act as their "team", and survives economic stages where the rules keep changing. Tone: humor and satire.

## Design decisions

- **2026-12-03** — Working title: **Todo Sube** (inflation + SUBE card pun). Possible edition joke later: "Versión Blue" / "Versión Oficial".
- **2026-12-03** — Visual style: Game Boy, 4-color green palette, top-down map, turn-based encounters (like Pokémon Red/Yellow).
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

## Tech

- Rust stable + `macroquad`. Desktop (Windows) for dev, WebAssembly for release.
- Project folder: outside OneDrive (OneDrive slows down builds and locks files in `target/`).

## Assets and licenses

_None yet._

## Current status

- Rust stable 1.100.1 is the default toolchain (was an old nightly before; switched 2026-12-03). `rust-analyzer` VS Code extension had to be updated/restarted to read proc-macro metadata from the newer rustc.
- Project created, `macroquad` 0.4.16.
- `src/tile.rs`: `Tile` enum (Street, Sidewalk, Grass, Wall, Water, Door) with `is_walkable` and unit tests. Pure logic, no macroquad. Wall and Water block; Door is walkable so it can trigger events later (2026-12-03).
- `src/map.rs`: hardcoded 10×9 neighborhood (`Map` type).
- `src/player.rs`: `Player` position in tiles (2026-12-03), `Direction`, `try_move` with unit tests.
- `src/main.rs`: input and drawing with placeholder shapes on a 160×144 render target, scaled by a whole number. Arrow keys move one tile per press.
- Player movement written by the agent; Nicolas tried it (walking, walls, door work). He could not tell water apart at first; fixed with new grass tufts and water waves animated with `get_time()` (he liked it).
- Concept to revisit: why logic is testable without a window (no macroquad dependency, not `#[cfg(test)]` itself).
- Nicolas often asks the agent to write the code after a first attempt or hint; he did the `cargo add` step and the first grid drawing himself.

- `src/game.rs`: `Game` + `State` (Walking / Reading), pure logic with tests. Stepping on a door opens a dialog; Z, Enter or Space closes it (2026-12-03). Reviewed and approved by Nicolas.
- `src/text.rs`: all player-facing strings; manual line breaks, about 20 characters per line.

## Next steps

1. Nicer visuals (Nicolas asked, tired of squares): player sprite and smooth walking with 2 frames, then tile sprites.
2. First turn-based encounter (candidate: the paperwork clerk behind the door).
3. Hold a key to keep walking.

`State` is now handled with exhaustive `match` everywhere (no `_`), so new variants fail to compile until handled.

## Open questions

- Check that "Todo Sube" isn't already used by another game (itch.io / Google).
- Exact win condition for the house route (how much money, by when?).
- How does the player get new objects (find, buy, win from encounters)?
- How do stages advance (time, story events, money)?

## Parked ideas

- **Mitos del Sur**: Pokémon-like RPG with creatures from Argentine folklore. Paused; possible second game.
