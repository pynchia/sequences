use macroquad::prelude::*;

const WINDOW_WIDTH:f32 = 1170.0 * 2.0;
const WINDOW_HEIGHT:f32 = 540.0 * 2.0;
const WINDOW_HEIGHT2:f32 = WINDOW_HEIGHT / 2.0;
const SCALE_FACTOR:f32 = 5.0;
const NUM_ELEMENTS:u32 = 1000;
const COLOR_FWD:Color = Color::new(0.56, 0.56, 0.56, 1.00);
const COLOR_BWD:Color = Color::new(0.72, 0.0, 0.02, 1.00);


fn window_conf() -> Conf {
    Conf {
        window_title: "Recaman".to_owned(),
        // platform: miniquad::conf::Platform {
        //     linux_backend: miniquad::conf::LinuxBackend::WaylandOnly,
        //     ..Default::default()
        // },
        // fullscreen: true,
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}


#[macroquad::main(window_conf)]
async fn main() {
    let mut results: Vec<f32> = Vec::new();

    // set the stage
    // set_camera(&Camera2D {
    //     zoom: vec2(2.0 / WINDOW_WIDTH, 2.0 / WINDOW_HEIGHT),
    //     // zoom: vec2(1.0, WINDOW_WIDTH / WINDOW_HEIGHT),
    //     target: vec2(WINDOW_WIDTH / 2.0, 0.0),
    //     ..Default::default()
    // });

    // apply the function to all values
    for n in 0..NUM_ELEMENTS {
        results.push(recaman(n, &results));
    }    
 
    clear_background(BLACK);
    loop {
        let mut prev_val: f32 = 0.0;
        let mut y_factor: f32 = 1.0;
        for &val in &results {
            draw_value(val, prev_val, y_factor);
            prev_val = val;
            y_factor = - y_factor;
        }
        next_frame().await;
    }
}


fn recaman(n: u32, results: &[f32]) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let prev_val = results.last().unwrap();
    let possible_next_val = prev_val - n as f32;
    if possible_next_val < 0.0 {
        return prev_val + n as f32;
    }
    if results.contains(&possible_next_val) {
        return prev_val + n as f32;
    }
    possible_next_val
}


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
