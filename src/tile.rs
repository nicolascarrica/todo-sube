/// The kind of terrain in one cell of the map grid.
/// Pure game logic: no rendering or input code lives here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    /// Walkable road.
    Street,
    /// Walkable park / plaza.
    Grass,
    /// Blocks movement (house and building walls).
    Wall,
    /// Entrance to a building. Walkable, because stepping on it will trigger something later.
    Door,
}

impl Tile {
    /// Can the player stand on this tile?
    pub fn is_walkable(&self) -> bool {
        match self {
            Tile::Street => true,
            Tile::Grass => true,
            Tile::Door => true,
            Tile::Wall => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_blocks_movement() {
        assert!(!Tile::Wall.is_walkable());
    }

    #[test]
    fn street_grass_and_door_are_walkable() {
        assert!(Tile::Street.is_walkable());
        assert!(Tile::Grass.is_walkable());
        assert!(Tile::Door.is_walkable());
    }
}
