/// What kind of building a wall belongs to. Each kind has its own look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facade {
    House,
    Kiosk,
    Office,
    Bank,
    Apartments,
    Pizzeria,
    Vet,
    Chalet,
    Agency,
    Quiniela,
    Realty,
    Market,
    Ph,
    Duplex,
    Cottage,
}

/// The places the player can go into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Home,
    Kiosk,
    PaperworkWindow,
    Bank,
    /// An apartment building.
    Building,
    Pizzeria,
    Vet,
    /// A house in the new part of town.
    Chalet,
    /// Where vehicles are sold.
    Agency,
    /// The betting shop.
    Quiniela,
    /// Where the house is bought.
    Realty,
    /// The supermarket.
    Market,
    /// Homes in the south of town, where some dogs live.
    Ph,
    Duplex,
    Cottage,
}

impl Place {
    /// The building this door belongs to.
    pub fn facade(self) -> Facade {
        match self {
            Place::Home => Facade::House,
            Place::Kiosk => Facade::Kiosk,
            Place::PaperworkWindow => Facade::Office,
            Place::Bank => Facade::Bank,
            Place::Building => Facade::Apartments,
            Place::Pizzeria => Facade::Pizzeria,
            Place::Vet => Facade::Vet,
            Place::Chalet => Facade::Chalet,
            Place::Agency => Facade::Agency,
            Place::Quiniela => Facade::Quiniela,
            Place::Realty => Facade::Realty,
            Place::Market => Facade::Market,
            Place::Ph => Facade::Ph,
            Place::Duplex => Facade::Duplex,
            Place::Cottage => Facade::Cottage,
        }
    }
}

/// Things and people standing on the sidewalk or the street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prop {
    Lamp,
    Bench,
    Bin,
    BusStop,
    YellowCar,
    RedCar,
    TrafficLight,
    Mailbox,
    Hydrant,
    Crate,
    Fence,
    Woman,
    Worker,
    Builder,
    GreenCar,
    YellowVan,
    RedVan,
}

/// The kind of terrain in one cell of the map grid.
/// Pure game logic: no rendering or input code lives here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// Walkable asphalt.
    Street,
    /// Asphalt with a dashed lane line.
    Lane,
    /// Pedestrian crossing.
    Crosswalk,
    /// The dashed line of a street that runs up and down.
    VerticalLane,
    /// Pedestrian crossing over a street that runs up and down.
    VerticalCrosswalk,
    /// Walkable sidewalk.
    Sidewalk,
    /// Walkable park / plaza.
    Grass,
    /// Blocks movement (fountains, ponds).
    Water,
    /// Blocks movement.
    Tree,
    /// Blocks movement (house and building walls).
    Wall(Facade),
    /// Entrance to a building. Walkable: stepping on it triggers something.
    Door(Place),
    /// Blocks movement.
    Prop(Prop),
}

impl Tile {
    /// Can the player stand on this tile?
    pub fn is_walkable(self) -> bool {
        match self {
            Tile::Street
            | Tile::Lane
            | Tile::Crosswalk
            | Tile::VerticalLane
            | Tile::VerticalCrosswalk
            | Tile::Sidewalk
            | Tile::Grass
            | Tile::Door(_) => true,
            Tile::Water | Tile::Tree | Tile::Wall(_) | Tile::Prop(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obstacles_block_movement() {
        assert!(!Tile::Wall(Facade::Kiosk).is_walkable());
        assert!(!Tile::Water.is_walkable());
        assert!(!Tile::Tree.is_walkable());
        assert!(!Tile::Prop(Prop::Bench).is_walkable());
    }

    #[test]
    fn ground_tiles_and_doors_are_walkable() {
        assert!(Tile::Street.is_walkable());
        assert!(Tile::Crosswalk.is_walkable());
        assert!(Tile::Sidewalk.is_walkable());
        assert!(Tile::Grass.is_walkable());
        assert!(Tile::Door(Place::Kiosk).is_walkable());
    }
}
