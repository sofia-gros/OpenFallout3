pub fn g0061f480_fn_0(env: &mut Env) -> f32 {
    let mut w: f32 = 0.0;
    let mut h: f32 = 0.0;
    let mut hv: f32 = 0.0;
    let mut h2: f64 = 0.0;
    let mut d: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 10;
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
    r = (env.x87_div((h as f64), (d as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (((((h2 as f64) / (w as f64)) as f64) * (1280.0f64 as f64)) as f32);
    d = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = 960.0f32;
    d = __t2;
    __pc = 2;
    }
    5 => {
    __pc = if ((h2 as f64) > (w as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    h2 = (hv as f64);
    __pc = 6;
    }
    8 => {
    hv = h;
    __pc = 7;
    }
    9 => {
    h = (env.g::<i32>(62) as f32);
    __pc = 8;
    }
    10 => {
    w = (env.g::<i32>(63) as f32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
