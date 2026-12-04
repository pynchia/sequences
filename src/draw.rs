use macroquad::prelude::*;


pub fn draw_value(val: f32, prev_val: f32, y_factor: f32) {
    // draw_line(prev_val, 0.0 , val, 100.0 * y_factor, 1.0, RED);
    draw_rectangle_lines(
        prev_val,
        if y_factor > 0.0 {0.0} else {-100.0} ,
        val -  prev_val,
        100.0,
        1.0,
        if y_factor > 0.0 {RED} else {WHITE}
    );
}
