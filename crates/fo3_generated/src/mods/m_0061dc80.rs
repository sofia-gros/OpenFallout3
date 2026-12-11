pub fn g0061dc80_fn_1(env: &mut Env) -> u8 {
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

pub fn g0061dc80_fn_0(env: &mut Env) -> f32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.g::<i32>(106) as f32);
    __pc = 0;
    }
    2 => {
    return (env.g::<i32>(105) as f32);
    __pc = 1;
    }
    3 => {
    __pc = if (g0061dc80_fn_1(env) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
