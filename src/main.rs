use macroquad::prelude::*;

// Temporary allow: nothing uses Tile outside the tests yet.
#[allow(dead_code)]
mod tile;

// Classic Game Boy palette, from darkest to lightest.
const GB_DARKEST: Color = Color::new(15.0 / 255.0, 56.0 / 255.0, 15.0 / 255.0, 1.0);
const GB_DARK: Color = Color::new(48.0 / 255.0, 98.0 / 255.0, 48.0 / 255.0, 1.0);
const GB_LIGHT: Color = Color::new(139.0 / 255.0, 172.0 / 255.0, 15.0 / 255.0, 1.0);
const GB_LIGHTEST: Color = Color::new(155.0 / 255.0, 188.0 / 255.0, 15.0 / 255.0, 1.0);

#[macroquad::main("Todo Sube")]
async fn main() {
    loop {
        clear_background(GB_LIGHTEST);

        // Temporary: show the other three colors so we can see the whole palette.
        draw_rectangle(20.0, 20.0, 60.0, 60.0, GB_LIGHT);
        draw_rectangle(100.0, 20.0, 60.0, 60.0, GB_DARK);
        draw_rectangle(180.0, 20.0, 60.0, 60.0, GB_DARKEST);

        next_frame().await;
    }
}
