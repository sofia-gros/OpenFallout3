pub fn g0061e250_fn_0(env: &mut Env) -> f32 {
    let mut width: f32 = 0.0;
    let mut height: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1280.0f32;
    __pc = 0;
    }
    2 => {
    return (((env.x87_div((width as f64), (height as f64)) as f64) * (960.0f64 as f64)) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if ((width as f64) > (height as f64)) { 2 } else { 1 };
    }
    4 => {
    height = (env.g::<i32>(62) as f32);
    __pc = 3;
    }
    5 => {
    width = (env.g::<i32>(63) as f32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
