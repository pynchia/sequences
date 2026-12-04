use macroquad::prelude::*;


pub fn draw_value(val: f32) {
    draw_line(val, -100.0, val, 100.0, 1.0, RED);
}
