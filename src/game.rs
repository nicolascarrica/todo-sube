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

/// Everything that changes while playing.
pub struct Game {
    pub map: Map,
    pub player: Player,
    pub state: State,
}

impl Game {
    pub fn new(map: Map, player: Player) -> Self {
        Game {
            map,
            player,
            state: State::Walking,
        }
    }

    /// Handles an arrow key. Ignored while a dialog is open.
    pub fn walk(&mut self, direction: Direction) {
        match self.state {
            State::Walking => {}
            State::Reading { .. } => return,
        }

        let moved = self.player.try_move(direction, &self.map);

        // Only react when the player actually arrives on a tile, not when bumping a wall.
        if moved && self.map[self.player.row][self.player.column] == Tile::Door {
            self.state = State::Reading {
                message: text::DOOR_CLOSED,
            };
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

    #[test]
    fn stepping_on_a_door_opens_a_dialog() {
        let mut game = game_below_door();
        game.walk(Direction::Up);
        assert_eq!(
            game.state,
            State::Reading {
                message: text::DOOR_CLOSED
            }
        );
    }

    #[test]
    fn cannot_walk_while_reading() {
        let mut game = game_below_door();
        game.walk(Direction::Up);
        game.walk(Direction::Down);
        assert_eq!(game.player, Player::new(3, 4));
    }

    #[test]
    fn confirm_closes_the_dialog_and_allows_walking() {
        let mut game = game_below_door();
        game.walk(Direction::Up);
        game.confirm();
        game.walk(Direction::Down);
        assert_eq!(game.state, State::Walking);
        assert_eq!(game.player, Player::new(3, 5));
    }

    #[test]
    fn bumping_a_wall_from_a_door_does_not_reopen_the_dialog() {
        let mut game = game_below_door();
        game.walk(Direction::Up);
        game.confirm();
        game.walk(Direction::Up); // There is a wall above the door.
        assert_eq!(game.state, State::Walking);
    }
}
