pub fn g0051df30_m_FUN_0051df30_0(env: &mut Env, this_: u32, index: i32) -> f32 {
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
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 180) + ((index as u32) * 4));
    value = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    value = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (((index as i32) < (17 as i32)) && (((index as u32) as u32) < (env.fix::<u32>(this_ + 184) as u32))) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
