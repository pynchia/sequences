use macroquad::prelude::*;

const WINDOW_WIDTH:f32 = 1800.0;
const WINDOW_HEIGHT:f32 = 900.0;
const NUM_ELEMENTS:u32 = 1500;
const COLOR_FWD:Color = Color::new(0.55, 0.0, 0.0, 1.00);
const COLOR_BWD:Color = Color::new(0.6, 0.6, 0.6, 1.00);


fn window_conf() -> Conf {
    Conf {
        window_title: "Recaman".to_owned(),
        // platform: miniquad::conf::Platform {
        //     linux_backend: miniquad::conf::LinuxBackend::WaylandOnly,
        //     ..Default::default()
        // },
        fullscreen: true,
        // window_width: WINDOW_WIDTH as i32,
        // window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}


#[macroquad::main(window_conf)]
async fn main() {
    let mut results: Vec<f32> = Vec::new();

    // set the stage
    set_camera(&Camera2D {
        zoom: vec2(2.0 / WINDOW_WIDTH, 2.0 / WINDOW_HEIGHT),
        target: vec2(WINDOW_WIDTH / 2.0, 0.0),
        ..Default::default()
    });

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
