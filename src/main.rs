use macroquad::prelude::*;
mod calc;
mod draw;

const WINDOW_WIDTH:f32 = 1024.0;
const WINDOW_HEIGHT:f32 = 800.0;
const NUM_ELEMENTS:u32 = 500;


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

    let calc_function = calc::get_calc_function_by_name("sinx_x").expect("no such sequence!");
    // apply the function to all values
    for n in 0..NUM_ELEMENTS {
        results.push(calc_function(n));
    }    
 
    clear_background(BLACK);
    loop {
        let mut prev_val: f32 = 0.0;
        let mut y_factor: f32 = 1.0;
        for &val in &results {
            draw::draw_value(val, prev_val, y_factor);
            prev_val = val;
            y_factor = - y_factor;
        }
        next_frame().await;
    }
}
