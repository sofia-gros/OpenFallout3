pub fn g0061f420_fn_0(env: &mut Env) -> f32 {
    let mut w: f32 = 0.0;
    let mut h: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return s;
    __pc = 0;
    }
    2 => {
    s = (((r as f64) * (0.5f64 as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (((env.x87_div((h as f64), (w as f64)) as f64) * (1280.0f64 as f64)) as f32);
    r = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = env.g::<f32>(70);
    r = __t2;
    __pc = 2;
    }
    5 => {
    __pc = if ((h as f64) > (w as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    h = (env.g::<i32>(62) as f32);
    __pc = 6;
    }
    8 => {
    w = (env.g::<i32>(63) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
