use crate::map::Map;
use crate::player::{Direction, Player};
use crate::text;
use crate::tile::Tile;

/// What the game is doing right now. Each state accepts different input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// The player moves around the map.
    Walking,
    /// A dialog box is open; the player cannot move until it is closed.
    Reading { message: &'static str },
}

/// Time it takes to walk from one tile to the next.
const STEP_SECONDS: f32 = 0.22;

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
}

impl Game {
    pub fn new(map: Map, player: Player) -> Self {
        Game {
            map,
            player,
            state: State::Walking,
            step: None,
            steps_taken: 0,
        }
    }

    /// Starts a step. Ignored while a dialog is open or a step is still in progress.
    pub fn walk(&mut self, direction: Direction) {
        match self.state {
            State::Walking => {}
            State::Reading { .. } => return,
        }
        if self.step.is_some() {
            return;
        }

        let from = (self.player.column, self.player.row);
        if self.player.try_move(direction, &self.map) {
            self.step = Some(Step {
                from,
                progress: 0.0,
            });
        }
    }

    /// Advances time by `seconds`.
    pub fn update(&mut self, seconds: f32) {
        let Some(step) = &mut self.step else {
            return;
        };
        step.progress += seconds / STEP_SECONDS;
        if step.progress < 1.0 {
            return;
        }

        self.step = None;
        self.steps_taken += 1;

        // React only on arrival, so bumping a wall while on a door does nothing.
        if self.map[self.player.row][self.player.column] == Tile::Door {
            self.state = State::Reading {
                message: text::DOOR_CLOSED,
            };
        }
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

    /// Animation frame: 0 is standing, 1 and 2 are each foot forward.
    pub fn walk_frame(&self) -> usize {
        match self.step {
            Some(step) if step.progress < 0.5 => 1 + (self.steps_taken % 2) as usize,
            _ => 0,
        }
    }

    /// Handles the confirm key: closes the dialog, if there is one.
    pub fn confirm(&mut self) {
        match self.state {
            State::Reading { .. } => self.state = State::Walking,
            State::Walking => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::neighborhood;

    /// A game with the player standing just below the door.
    fn game_below_door() -> Game {
        Game::new(neighborhood(), Player::new(3, 5))
    }

    /// Walks one whole step.
    fn full_step(game: &mut Game, direction: Direction) {
        game.walk(direction);
        game.update(STEP_SECONDS);
    }

    const READING: State = State::Reading {
        message: text::DOOR_CLOSED,
    };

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
        game.confirm();
        full_step(&mut game, Direction::Down);
        assert_eq!(game.state, State::Walking);
        assert_eq!(game.player.position(), (3, 5));
    }

    #[test]
    fn bumping_a_wall_from_a_door_does_not_reopen_the_dialog() {
        let mut game = game_below_door();
        full_step(&mut game, Direction::Up);
        game.confirm();
        full_step(&mut game, Direction::Up); // There is a wall above the door.
        assert_eq!(game.state, State::Walking);
    }
}
