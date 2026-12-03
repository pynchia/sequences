use macroquad::prelude::*;


const WINDOW_WIDTH:f32 = 1024.0;
const WINDOW_HEIGHT:f32 = 800.0;
const NUM_ELEMENTS:u32 = 10;

fn window_conf() -> Conf {
    Conf {
        window_title: "Shapes".to_owned(),
        platform: miniquad::conf::Platform {
            linux_backend: miniquad::conf::LinuxBackend::WaylandOnly,
            ..Default::default()
        },
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}


#[macroquad::main(window_conf)]
async fn main() {
    let mut results: Vec<f32> = Vec::new();

    // calc all the values
    for n in 0..NUM_ELEMENTS {
        results.push(fibonacci(n));
    }

    // set the stage
    set_camera(&Camera2D {
        zoom: vec2(2.0 / WINDOW_WIDTH, 2.0 / WINDOW_HEIGHT),
        target: vec2(WINDOW_WIDTH / 2.0, 0.0),
        ..Default::default()
    });
    
    clear_background(BLACK);
    loop {
        for &val in &results {
            draw_line(val, 100.0, val, -100.0, 1.0, RED); 
        }
        next_frame().await;
    }
}


fn fibonacci(n: u32) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let (mut n2, mut n1) = (0.0f32, 1.0f32);
    for _ in 1..n {
        (n2, n1) = (n1, n2 + n1);
    }
    n1
}


// fn recaman(n: i32) -> Result<i32, String> {

// }
