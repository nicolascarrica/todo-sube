use crate::tile::Place;

/// The kiosk's odd job: hand out flyers at some doors, then come back to get paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flyers {
    /// The player has no flyers.
    NotCarrying,
    /// Each flag says whether that door already got its flyer.
    Delivering { bank: bool, building: bool },
}

impl Flyers {
    /// A fresh stack, with nothing delivered yet.
    pub fn new_stack() -> Self {
        Flyers::Delivering {
            bank: false,
            building: false,
        }
    }

    /// Leaves a flyer at `place`. Returns false if there was nothing to leave there.
    pub fn deliver(&mut self, place: Place) -> bool {
        let Flyers::Delivering { bank, building } = self else {
            return false;
        };
        let delivered = match place {
            Place::Bank => bank,
            Place::Building => building,
            Place::Home
            | Place::Kiosk
            | Place::PaperworkWindow
            | Place::Pizzeria
            | Place::Vet
            | Place::Chalet
            | Place::Agency
            | Place::Quiniela
            | Place::Realty
            | Place::Market
            | Place::Ph
            | Place::Duplex
            | Place::Cottage => return false,
        };
        if *delivered {
            return false;
        }
        *delivered = true;
        true
    }

    pub fn all_delivered(self) -> bool {
        self == Flyers::Delivering {
            bank: true,
            building: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_doors_are_needed() {
        let mut flyers = Flyers::new_stack();
        assert!(flyers.deliver(Place::Bank));
        assert!(!flyers.all_delivered());
        assert!(flyers.deliver(Place::Building));
        assert!(flyers.all_delivered());
    }

    #[test]
    fn a_door_takes_only_one_flyer() {
        let mut flyers = Flyers::new_stack();
        assert!(flyers.deliver(Place::Bank));
        assert!(!flyers.deliver(Place::Bank));
    }

    #[test]
    fn nothing_to_deliver_without_flyers() {
        let mut flyers = Flyers::NotCarrying;
        assert!(!flyers.deliver(Place::Bank));
        assert_eq!(flyers, Flyers::NotCarrying);
    }
}
