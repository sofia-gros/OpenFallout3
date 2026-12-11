pub fn g0072b090_m_FUN_0072b090_0(env: &mut Env, this_: u32) -> f32 {
    let mut result: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = 0.0f32;
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(this_ + 224);
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((env.fix::<f32>(this_ + 224) as f64) < (0.0f32 as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
