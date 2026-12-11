pub fn g004e9170_m_FUN_004e9170_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g004e9170_vdisp_1(env, env.fix::<u32>(this_ + 28));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004e9170_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
