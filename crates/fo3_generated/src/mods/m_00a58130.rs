pub fn g00a58130_fn_0(env: &mut Env, a: f32, b: f32) -> f32 {
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = (((2.0f64 as f64) - (b as f64)) as f32);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = b;
    r = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = (((4.0f64 as f64) - (b as f64)) as f32);
    r = __t3;
    __pc = 1;
    }
    5 => {
    __pc = if ((b as f64) > (0.0f32 as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = if ((a as f64) < (0.0f64 as f64)) { 2 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
