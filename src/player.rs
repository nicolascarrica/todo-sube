use crate::map::Map;

/// The four directions the player can walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// The player's position, measured in tiles (not pixels), and where they look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player {
    pub column: usize,
    pub row: usize,
    pub facing: Direction,
}

impl Player {
    /// A player standing at the given tile, looking down (towards the screen).
    pub fn new(column: usize, row: usize) -> Self {
        Player {
            column,
            row,
            facing: Direction::Down,
        }
    }

    /// The tile the player stands on, as (column, row). Only tests need it for now.
    #[cfg(test)]
    pub fn position(self) -> (usize, usize) {
        (self.column, self.row)
    }

    /// The tile next to the player in `direction`, as (column, row).
    /// None if that would mean a negative column or row.
    pub fn next_tile(self, direction: Direction) -> Option<(usize, usize)> {
        // `checked_sub` returns None instead of going below zero.
        match direction {
            Direction::Up => self.row.checked_sub(1).map(|row| (self.column, row)),
            Direction::Down => Some((self.column, self.row + 1)),
            Direction::Left => self.column.checked_sub(1).map(|column| (column, self.row)),
            Direction::Right => Some((self.column + 1, self.row)),
        }
    }

    /// Turns towards `direction` and moves one tile if the destination is inside the map
    /// and walkable.
    /// Otherwise the player stays where they are. Returns whether the player moved.
    pub fn try_move(&mut self, direction: Direction, map: &Map) -> bool {
        // Turn even if the way is blocked.
        self.facing = direction;

        let Some((column, row)) = self.next_tile(direction) else {
            return false;
        };

        // `get` returns None past the end of the array instead of crashing.
        let Some(tile) = map.get(row).and_then(|tiles| tiles.get(column)) else {
            return false;
        };

        if !tile.is_walkable() {
            return false;
        }

        self.column = column;
        self.row = row;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{neighborhood, MAP_COLS, MAP_ROWS};
    use crate::tile::Tile;

    #[test]
    fn moves_onto_a_walkable_tile() {
        let mut player = Player::new(1, 5);
        player.try_move(Direction::Right, &neighborhood());
        assert_eq!(player.position(), (2, 5));
    }

    #[test]
    fn wall_blocks_the_player() {
        let mut player = Player::new(2, 5);
        player.try_move(Direction::Up, &neighborhood());
        assert_eq!(player.position(), (2, 5));
    }

    #[test]
    fn water_blocks_the_player() {
        let mut player = Player::new(6, 5);
        player.try_move(Direction::Down, &neighborhood());
        assert_eq!(player.position(), (6, 5));
    }

    #[test]
    fn can_step_into_a_door() {
        let mut player = Player::new(3, 5);
        player.try_move(Direction::Up, &neighborhood());
        assert_eq!(player.position(), (3, 4));
    }

    #[test]
    fn turns_even_when_blocked() {
        let mut player = Player::new(1, 5);
        player.try_move(Direction::Left, &neighborhood());
        assert_eq!(player.facing, Direction::Left);
        assert_eq!(player.position(), (1, 5));
    }

    #[test]
    fn cannot_leave_the_map() {
        // A map with no walls, so only the edges can stop the player.
        let open_map: Map = [[Tile::Street; MAP_COLS]; MAP_ROWS];

        let mut player = Player::new(0, 0);
        player.try_move(Direction::Up, &open_map);
        player.try_move(Direction::Left, &open_map);
        assert_eq!(player.position(), (0, 0));

        let mut player = Player::new(MAP_COLS - 1, MAP_ROWS - 1);
        player.try_move(Direction::Down, &open_map);
        player.try_move(Direction::Right, &open_map);
        assert_eq!(player.position(), (MAP_COLS - 1, MAP_ROWS - 1));
    }
}
