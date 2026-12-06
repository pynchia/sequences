use macroquad::prelude::*;

pub const WINDOW_WIDTH:f32 = 1170.0;
pub const WINDOW_HEIGHT:f32 = 540.0;
const WINDOW_HEIGHT2:f32 = WINDOW_HEIGHT / 2.0;
const SCALE_FACTOR:f32 = 4.0;
const COLOR_FWD:Color = Color::new(0.56, 0.56, 0.56, 1.00);
const COLOR_BWD:Color = Color::new(0.72, 0.0, 0.02, 1.00);


pub fn draw_value(val: f32, prev_val: f32, y_factor: f32) {
    let wh = (val -  prev_val).abs();
    let wh2 = wh / 2.0;
    let color = if val > prev_val {COLOR_FWD} else {COLOR_BWD};

    // draw_rectangle_lines(
    //     if val < prev_val {val} else {prev_val},
    //     // 0.0,
    //     if y_factor < 0.0 {- wh} else {0.0},
    //     wh,
    //     wh,
    //     1.0,
    //     color,
    // );
    draw_arc(
        (if val < prev_val {val + wh2} else {prev_val + wh2}) * SCALE_FACTOR,
        WINDOW_HEIGHT2,
        180,
        wh2 * SCALE_FACTOR,
        if y_factor < 0.0 {180.0} else {0.0},
        1.0,
        // if y_factor < 0.0 {0.0} else {180.0},
        180.0,
        color,
    );
}
