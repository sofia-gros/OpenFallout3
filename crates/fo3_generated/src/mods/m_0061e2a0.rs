pub fn g0061e2a0_fn_0(env: &mut Env) -> f32 {
    let mut first: f32 = 0.0;
    let mut second: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(109);
    __pc = 0;
    }
    2 => {
    return (((env.x87_div((second as f64), (first as f64)) as f64) * (1280.0f64 as f64)) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if ((second as f64) > (first as f64)) { 2 } else { 1 };
    }
    4 => {
    second = (env.g::<i32>(62) as f32);
    __pc = 3;
    }
    5 => {
    first = (env.g::<i32>(63) as f32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
