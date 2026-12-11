pub fn g0076e160_m_FUN_0076e160_0(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = 1.0f32;
    value = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(this_ + 100);
    value = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (((((env.fix::<u32>(this_ + 96) as u32) >> ((17) as u32)) as u32) & (1 as u32)) != 0) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
