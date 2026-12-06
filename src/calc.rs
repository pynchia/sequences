use std::collections::HashMap;
use std::sync::LazyLock;
use memoize::memoize;


type SequenceFn = fn(u32) -> f32;
const SEQUENCE_FUNCTIONS: LazyLock<HashMap<&str, SequenceFn>> =
    LazyLock::new(|| HashMap::from([
        ("fibonacci", fibonacci as SequenceFn),
        ("sinx_x", sin_fun as SequenceFn),
        ("alternate", alternate as SequenceFn),
    ]));


pub fn get_calc_function_by_name(name: &str) -> Option<SequenceFn> {
    SEQUENCE_FUNCTIONS.get(name).copied()
}

// sequence functions from here on

#[memoize]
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


fn sin_fun(n: u32) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let nf = n as f32;
    nf.to_radians().sin()*nf * 30.0 - nf.to_radians().cos()*nf
}


fn alternate(n: u32) -> f32 {
    let nf = n as f32;
    let res = (-1.0f32).powf(nf) * nf;
    println!("s({n}) = {res}");
    res
}
