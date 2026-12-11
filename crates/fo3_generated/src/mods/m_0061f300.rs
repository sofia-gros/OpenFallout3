pub fn g0061f300_fn_0(env: &mut Env) -> f32 {
    let mut width: f32 = 0.0;
    let mut height: f32 = 0.0;
    let mut extent: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((-(extent as f64)) as f64) * (0.5f64 as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.x87_div((width as f64), (height as f64)) as f64) * (env.g::<f64>(145) as f64)) as f32);
    extent = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(146);
    extent = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((width as f64) > (height as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    height = (env.g::<i32>(62) as f32);
    __pc = 5;
    }
    7 => {
    width = (env.g::<i32>(63) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
