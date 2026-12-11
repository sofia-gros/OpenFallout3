pub fn g0051e030_m_FUN_0051e030_0(env: &mut Env, this_: u32) -> f32 {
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
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 56));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 56) != PTR_NULL) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
