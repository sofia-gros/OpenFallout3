pub fn g0061dcb0_fn_1(env: &mut Env) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u8>(394);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0061dcb0_fn_0(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((if (g0061dcb0_fn_1(env) != 0) { env.g::<i32>(155) } else { env.g::<i32>(156) }) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
