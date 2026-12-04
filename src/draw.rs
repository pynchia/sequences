use macroquad::prelude::*;


const COLOR_FWD:Color = Color::new(0.55, 0.0, 0.0, 1.00);
const COLOR_BWD:Color = Color::new(0.6, 0.6, 0.6, 1.00);


pub fn draw_value(val: f32, prev_val: f32, y_factor: f32) {
    let wh = (val -  prev_val).abs();
    let color = if val > prev_val {COLOR_FWD} else {COLOR_BWD};

    draw_rectangle_lines(
        if val < prev_val {val} else {prev_val},
        // 0.0,
        if y_factor < 0.0 {- wh} else {0.0},
        wh,
        wh,
        1.0,
        color,
    );
    // draw_arc(val+wh/2.0, 0.0, 100, wh, 0.0, 180.0, 1.0, color);
}
