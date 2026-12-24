//! What the player wants to do, no matter if it came from a key or a finger.

use macroquad::math::{Rect, Vec2};

/// The buttons of the game, like the ones on a handheld console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    Phone,
    Mate,
}

/// The button drawn under `point`, or `None` if it falls outside all of them.
pub fn button_at(buttons: &[(Button, Rect)], point: Vec2) -> Option<Button> {
    buttons
        .iter()
        .find(|(_, area)| area.contains(point))
        .map(|(button, _)| *button)
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::vec2;

    fn two_buttons() -> [(Button, Rect); 2] {
        [
            (Button::Left, Rect::new(0.0, 0.0, 20.0, 20.0)),
            (Button::A, Rect::new(100.0, 0.0, 20.0, 20.0)),
        ]
    }

    #[test]
    fn a_finger_on_a_button_presses_it() {
        let pressed = button_at(&two_buttons(), vec2(110.0, 10.0));
        assert_eq!(pressed, Some(Button::A));
    }

    #[test]
    fn a_finger_between_buttons_presses_nothing() {
        let pressed = button_at(&two_buttons(), vec2(60.0, 10.0));
        assert_eq!(pressed, None);
    }
}
