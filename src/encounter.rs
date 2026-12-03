//! Rules of a turn-based encounter. Pure logic: randomness comes in as numbers
//! from outside, so every outcome can be tested.

use crate::text;

pub const MAX_PATIENCE: u32 = 20;
pub const MAX_PAPERWORK: u32 = 24;

const REBUSQUE_DAMAGE: u32 = 4;
const CHAMUYO_DAMAGE: u32 = 8;
const CHAMUYO_CHANCE: u32 = 60;
const CONTACTO_DAMAGE: u32 = 12;
const RESPIRAR_HEAL: u32 = 7;

/// What the player can do on their turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Strong but may fail.
    Chamuyo,
    /// Weak but never fails.
    Rebusque,
    /// Very strong, only once.
    Contacto,
    /// Recovers patience.
    Respirar,
}

impl Action {
    /// In the order they appear in the menu.
    pub const ALL: [Action; 4] = [
        Action::Chamuyo,
        Action::Rebusque,
        Action::Contacto,
        Action::Respirar,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::Chamuyo => text::MENU_CHAMUYO,
            Action::Rebusque => text::MENU_REBUSQUE,
            Action::Contacto => text::MENU_CONTACTO,
            Action::Respirar => text::MENU_RESPIRAR,
        }
    }
}

/// Whose move it is to read or to choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The player picks an action from the menu.
    Choosing,
    /// Shows what just happened: the player's line and, if any, the clerk's answer.
    Report {
        player: &'static str,
        clerk: Option<&'static str>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encounter {
    pub patience: u32,
    pub paperwork: u32,
    pub contact_used: bool,
    /// Highlighted menu entry, as an index into `Action::ALL`.
    pub cursor: usize,
    pub phase: Phase,
}

impl Encounter {
    pub fn new() -> Self {
        Encounter {
            patience: MAX_PATIENCE,
            paperwork: MAX_PAPERWORK,
            contact_used: false,
            cursor: 0,
            phase: Phase::Choosing,
        }
    }

    pub fn cursor_up(&mut self) {
        self.cursor = (self.cursor + Action::ALL.len() - 1) % Action::ALL.len();
    }

    pub fn cursor_down(&mut self) {
        self.cursor = (self.cursor + 1) % Action::ALL.len();
    }

    /// Plays one turn. `player_roll` and `clerk_roll` are random numbers from 0 to 99.
    pub fn act(&mut self, action: Action, player_roll: u32, clerk_roll: u32) {
        let line = match action {
            Action::Chamuyo if player_roll < CHAMUYO_CHANCE => {
                self.advance_paperwork(CHAMUYO_DAMAGE);
                text::CHAMUYO_HIT
            }
            Action::Chamuyo => text::CHAMUYO_MISS,
            Action::Rebusque => {
                self.advance_paperwork(REBUSQUE_DAMAGE);
                text::REBUSQUE
            }
            Action::Contacto if self.contact_used => {
                // Not a turn: the clerk does not get to answer.
                self.phase = Phase::Report {
                    player: text::NO_CONTACTS,
                    clerk: None,
                };
                return;
            }
            Action::Contacto => {
                self.contact_used = true;
                self.advance_paperwork(CONTACTO_DAMAGE);
                text::CONTACTO
            }
            Action::Respirar => {
                self.patience = (self.patience + RESPIRAR_HEAL).min(MAX_PATIENCE);
                text::RESPIRAR
            }
        };

        let clerk = if self.paperwork == 0 {
            None
        } else {
            let (answer, damage) = match clerk_roll % 3 {
                0 => (text::CLERK_PHOTOCOPY, 3),
                1 => (text::CLERK_LUNCH, 4),
                _ => (text::CLERK_SYSTEM, 6),
            };
            // `saturating_sub` stops at zero: an unsigned number cannot be negative.
            self.patience = self.patience.saturating_sub(damage);
            Some(answer)
        };

        self.phase = Phase::Report {
            player: line,
            clerk,
        };
    }

    /// How the encounter ended, if it is over.
    pub fn result(&self) -> Option<Outcome> {
        if self.paperwork == 0 {
            Some(Outcome::Won)
        } else if self.patience == 0 {
            Some(Outcome::Lost)
        } else {
            None
        }
    }

    fn advance_paperwork(&mut self, amount: u32) {
        self.paperwork = self.paperwork.saturating_sub(amount);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebusque_always_advances_and_the_clerk_answers() {
        let mut fight = Encounter::new();
        fight.act(Action::Rebusque, 99, 0);
        assert_eq!(fight.paperwork, MAX_PAPERWORK - REBUSQUE_DAMAGE);
        assert_eq!(fight.patience, MAX_PATIENCE - 3);
    }

    #[test]
    fn chamuyo_can_fail() {
        let mut fight = Encounter::new();
        fight.act(Action::Chamuyo, CHAMUYO_CHANCE, 0);
        assert_eq!(fight.paperwork, MAX_PAPERWORK);
        fight.act(Action::Chamuyo, 0, 0);
        assert_eq!(fight.paperwork, MAX_PAPERWORK - CHAMUYO_DAMAGE);
    }

    #[test]
    fn the_contact_works_only_once_and_asking_again_is_free() {
        let mut fight = Encounter::new();
        fight.act(Action::Contacto, 0, 0);
        let after_first = (fight.paperwork, fight.patience);
        fight.act(Action::Contacto, 0, 0);
        assert_eq!((fight.paperwork, fight.patience), after_first);
    }

    #[test]
    fn breathing_never_exceeds_the_maximum() {
        let mut fight = Encounter::new();
        fight.act(Action::Respirar, 0, 0);
        assert!(fight.patience <= MAX_PATIENCE);
    }

    #[test]
    fn finishing_the_paperwork_wins_without_a_last_answer() {
        let mut fight = Encounter::new();
        fight.paperwork = 1;
        fight.act(Action::Rebusque, 0, 0);
        assert_eq!(fight.result(), Some(Outcome::Won));
        assert_eq!(fight.patience, MAX_PATIENCE);
    }

    #[test]
    fn running_out_of_patience_loses() {
        let mut fight = Encounter::new();
        fight.patience = 2;
        fight.act(Action::Rebusque, 0, 2);
        assert_eq!(fight.result(), Some(Outcome::Lost));
    }

    #[test]
    fn the_cursor_wraps_around() {
        let mut fight = Encounter::new();
        fight.cursor_up();
        assert_eq!(fight.cursor, Action::ALL.len() - 1);
        fight.cursor_down();
        assert_eq!(fight.cursor, 0);
    }
}
