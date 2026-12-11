pub fn g0061f3c0_fn_0(env: &mut Env) -> f32 {
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((-(r as f64)) as f64) * (0.5f64 as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.x87_div((b as f64), (a as f64)) as f64) * (1280.0f64 as f64)) as f32);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 960.0f32;
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((b as f64) > (a as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    b = (env.g::<i32>(62) as f32);
    __pc = 5;
    }
    7 => {
    a = (env.g::<i32>(207) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
