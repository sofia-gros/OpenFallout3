pub fn g004579e0_fn_1(env: &mut Env, value: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((value as f64)).sqrt() as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g004579e0_fn_0(env: &mut Env, value: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g004579e0_fn_1(env, value);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
