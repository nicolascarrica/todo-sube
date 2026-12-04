# AGENTS.md

Instructions for any AI coding agent working on this project.

## Project

A Game Boy Advance–style top-down RPG (inspired by the Pokémon games of that era) that satirizes everyday economic life in Argentina: inflation, red tape, currency controls, and the constant rule changes of the country. The core feeling: trying to get ahead while everything conspires against you.

- Working title: **Todo Sube** (pun on inflation and the SUBE transit card). Repo/folder: `todo-sube`.
- Owner: Nicolas, CS student at UNLP. This project is for his portfolio (junior dev job search), to relearn Rust, and ideally to earn some income (itch.io / web game portals).
- Project memory lives in `MEMORY.md`. Read it at the start of every session.

## How to work with Nicolas

Nicolas is learning. The goal is that he understands and can explain every part of the code in a job interview.

- **One thing at a time, in plain words.** One question or one task per message; avoid big tables and several new ideas at once.
- **Guided discovery first.** Before writing a full solution, explain the approach, ask him what he thinks, and let him try. Give hints before answers. If he asks you to write it or says he is lost, write it and then explain one key idea.
- **Small steps.** One feature or concept per step. Get it compiling and running before moving on.
- **Explain Rust in terms of Java** when useful (he knows Java and OOP well): traits vs interfaces, enums with data vs class hierarchies, ownership vs garbage collection, `Result` vs exceptions.
- **Explain the "why"** of each Rust concept the first time it shows up (borrowing, lifetimes, `match`, `Option`, etc.).
- Talk to him in **Spanish (Rioplatense)**.
- When he pushes back, check the facts and defend a correct answer. If he is right, say so plainly.

## Language rules

- **Code in English:** identifiers, comments, commit messages, docs inside the code. Nicolas wants to practice English.
- **In-game text in Rioplatense Spanish** (voseo, local humor). Keep all player-facing strings in data files or a dedicated module, not scattered in logic, so they are easy to edit or translate later.

## Tech stack

- Rust (stable), managed with `rustup`.
- Engine: `macroquad` (simple 2D, compiles to WebAssembly for browser builds).
- Targets: Windows desktop for development, `wasm32-unknown-unknown` for the web release.
- Maps: Tiled (`.tmx` / `.json`) once we have real maps; hardcoded grids are fine for early prototypes.
- Graphics: Game Boy Advance look, full color, 240×160 screen, 16×16 tiles. Third-party art packs. Only use assets whose license allows commercial use, and record the source and license in `MEMORY.md`.

## Code guidelines

- Every new stage or locked feature must be reachable with a debug shortcut (`cfg(debug_assertions)`), so testing it does not require replaying the game.
- Prefer clear, idiomatic Rust over clever Rust. This code must be explainable in an interview.
- Model game concepts with types: `enum` for states, item kinds, stages, actions; `struct` for entities; `match` for logic.
- Keep game logic (rules, combat, economy) separate from rendering and input, so logic can be unit-tested without a window.
- Write unit tests for game rules (combat math, inflation, item effects).
- Run `cargo fmt` and `cargo clippy` before committing; fix warnings.
- No new dependencies without explaining why and asking first.

## Workflow

1. At the start of a session: read `MEMORY.md`, then summarize where we left off and propose the next small step.
2. During the session: work in small, compiling increments. Run `cargo run` / `cargo test` to verify.
3. At the end of a session, or after any important decision: **update `MEMORY.md`** (status, decisions with date, next steps, open questions). Keep it short and current; summarize old entries instead of letting it grow forever.
4. Commit with clear English messages when a step works.

## Content guidelines

- Satire targets situations and invented archetypes (the endless paperwork office, the exploitative boss, the crypto-course seller, the local fixer). **Never** real politicians, real companies, or real people.
- Do not copy names, cards, or text from existing games (for example the board game "Remando en Dulce de Leche"). Everything must be original.
