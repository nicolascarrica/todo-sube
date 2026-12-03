/// The kind of terrain in one cell of the map grid.
/// Pure game logic: no rendering or input code lives here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// Walkable road.
    Street,
    /// Walkable sidewalk.
    Sidewalk,
    /// Walkable park / plaza.
    Grass,
    /// Blocks movement (house and building walls).
    Wall,
    /// Blocks movement (puddles, canals).
    Water,
    /// Entrance to a building. Walkable, because stepping on it will trigger something later.
    Door,
}

impl Tile {
    /// Can the player stand on this tile?
    // Temporary allow: only the tests use this until the player can move.
    #[allow(dead_code)]
    pub fn is_walkable(self) -> bool {
        match self {
            Tile::Street => true,
            Tile::Sidewalk => true,
            Tile::Grass => true,
            Tile::Door => true,
            Tile::Wall => false,
            Tile::Water => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_and_water_block_movement() {
        assert!(!Tile::Wall.is_walkable());
        assert!(!Tile::Water.is_walkable());
    }

    #[test]
    fn ground_tiles_and_door_are_walkable() {
        assert!(Tile::Street.is_walkable());
        assert!(Tile::Sidewalk.is_walkable());
        assert!(Tile::Grass.is_walkable());
        assert!(Tile::Door.is_walkable());
    }
}
