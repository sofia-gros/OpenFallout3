pub fn g0061f360_fn_0(env: &mut Env) -> f32 {
    let mut width: f32 = 0.0;
    let mut height: f32 = 0.0;
    let mut extent: f32 = 0.0;
    let mut half: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return half;
    __pc = 0;
    }
    2 => {
    half = (((extent as f64) * (0.5f64 as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (((env.x87_div((width as f64), (height as f64)) as f64) * (960.0f64 as f64)) as f32);
    extent = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = 1280.0f32;
    extent = __t2;
    __pc = 2;
    }
    5 => {
    __pc = if ((width as f64) > (height as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    height = (env.g::<i32>(62) as f32);
    __pc = 6;
    }
    8 => {
    width = (env.g::<i32>(63) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
