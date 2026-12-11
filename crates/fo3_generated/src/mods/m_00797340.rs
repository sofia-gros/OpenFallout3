pub fn g00797340_m_FUN_00795920_1(env: &mut Env, this_: u32, a: i32, b: i32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.cell::<f32>(57, ((((env.fix::<i32>(this_ + 36) as i32) * (3 as i32)) as u32) * 4) as usize);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00797340_fn_2(env: &mut Env, obj: u32, index: i32) -> f32 {
    let mut d: u32 = 0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_sub((env.fix::<f32>(d + 88) as f64), (v as f64)) as f32);
    __pc = 0;
    }
    2 => {
    return env.g::<f32>(47);
    __pc = 1;
    }
    3 => {
    __pc = if ((v as f64) == (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    v = env.fix::<f32>((d + 56) + ((index as u32) * 4));
    __pc = 3;
    }
    5 => {
    d = env.fix::<u32>(obj + 156);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00797340_m_FUN_00797340_0(env: &mut Env, this_: u32, owner: u32, value: u32) -> f64 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (g00797340_m_FUN_00795920_1(env, this_, (owner as i32), (value as i32)) as f64);
    __pc = 0;
    }
    2 => {
    return (env.g::<f32>(81) as f64);
    __pc = 1;
    }
    3 => {
    __pc = if ((g00797340_fn_2(env, (owner as u32), 0) as f64) >= (3.4028234663852886e38f64 as f64)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
