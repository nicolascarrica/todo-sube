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

/// The size of one arrow: after the shorter side of the window, but small enough
/// in squarer windows to leave the game its full size between the buttons.
fn unit(width: f32, height: f32) -> f32 {
    (width.min(height) * 0.13).min(width.max(height) * 0.075)
}

/// How much room to leave free on each side of the game, so the buttons do not
/// cover it. Held upright, the buttons fit under the game instead.
pub fn side_width(width: f32, height: f32) -> f32 {
    if width > height {
        unit(width, height) * 3.25 // The arrows plus their margin.
    } else {
        0.0
    }
}

/// Where each button goes in a window of this size: arrows on the left, the
/// rest on the right, all sized after the shorter side of the window.
pub fn layout(width: f32, height: f32) -> [(Button, Rect); 7] {
    let unit = unit(width, height);
    let margin = unit * 0.25;

    // The arrows form a cross inside a square of 3x3 units.
    let left = margin;
    let top = height - margin - unit * 3.0;
    let arrow = |col: f32, row: f32| Rect::new(left + col * unit, top + row * unit, unit, unit);

    let big = unit * 1.4;
    let a = Rect::new(width - margin - big, height - margin - unit * 1.7, big, big);
    let small_top = a.y - margin - unit;
    let mate = Rect::new(width - margin - unit, small_top, unit, unit);
    let phone = Rect::new(mate.x - margin - unit, small_top, unit, unit);

    [
        (Button::Up, arrow(1.0, 0.0)),
        (Button::Left, arrow(0.0, 1.0)),
        (Button::Right, arrow(2.0, 1.0)),
        (Button::Down, arrow(1.0, 2.0)),
        (Button::A, a),
        (Button::Phone, phone),
        (Button::Mate, mate),
    ]
}

/// The buttons under the fingers, in this frame and in the one before.
#[derive(Default)]
pub struct Pad {
    now: Vec<Button>,
    before: Vec<Button>,
}

impl Pad {
    /// Call once per frame with the position of every finger on the screen.
    pub fn update(&mut self, buttons: &[(Button, Rect)], fingers: &[Vec2]) {
        let held = fingers
            .iter()
            .filter_map(|finger| button_at(buttons, *finger))
            .collect();
        self.before = std::mem::replace(&mut self.now, held);
    }

    /// Whether a finger is on the button, like a key held down.
    pub fn is_down(&self, button: Button) -> bool {
        self.now.contains(&button)
    }

    /// Whether the button was touched just now, like a new key press.
    pub fn just_pressed(&self, button: Button) -> bool {
        self.is_down(button) && !self.before.contains(&button)
    }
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

    #[test]
    fn a_resting_finger_presses_only_once() {
        let mut pad = Pad::default();
        let finger = [vec2(110.0, 10.0)];

        pad.update(&two_buttons(), &finger);
        assert!(pad.just_pressed(Button::A));

        pad.update(&two_buttons(), &finger);
        assert!(pad.is_down(Button::A));
        assert!(!pad.just_pressed(Button::A));

        pad.update(&two_buttons(), &[]);
        assert!(!pad.is_down(Button::A));
    }

    #[test]
    fn buttons_stay_out_of_the_game_in_a_wide_window() {
        for (width, height) in [(844.0, 390.0), (960.0, 640.0), (1024.0, 768.0)] {
            let side = side_width(width, height);
            // The game is 480 wide on screen and should not have to shrink.
            assert!(width - side * 2.0 >= 480.0);
            for (_, area) in layout(width, height) {
                assert!(area.right() <= side + 0.01 || area.x >= width - side - 0.01);
            }
        }
    }

    #[test]
    fn buttons_fit_the_window_without_overlapping() {
        // A phone held both ways and the itch.io frame.
        for (width, height) in [(844.0, 390.0), (390.0, 844.0), (960.0, 640.0)] {
            let buttons = layout(width, height);
            for (i, (_, area)) in buttons.iter().enumerate() {
                assert!(area.x >= 0.0 && area.right() <= width);
                assert!(area.y >= 0.0 && area.bottom() <= height);
                for (_, other) in &buttons[i + 1..] {
                    // Neighbours may share an edge, but not an area.
                    let shared = area.intersect(*other);
                    assert!(shared.is_none_or(|s| s.w < 0.01 || s.h < 0.01));
                }
            }
        }
    }
}
