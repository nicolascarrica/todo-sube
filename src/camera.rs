//! Decides which part of the map is on screen. Pure math, no rendering.

/// Where the view starts along one axis, in pixels: centered on `focus`,
/// but never showing anything outside the world.
pub fn camera_start(focus: f32, view: f32, world: f32) -> f32 {
    (focus - view / 2.0).clamp(0.0, world - view).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_focus_in_the_middle_of_the_world() {
        assert_eq!(camera_start(300.0, 240.0, 480.0), 180.0);
    }

    #[test]
    fn stops_at_both_edges() {
        assert_eq!(camera_start(10.0, 240.0, 480.0), 0.0);
        assert_eq!(camera_start(470.0, 240.0, 480.0), 240.0);
    }
}
