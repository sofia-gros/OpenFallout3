pub fn g004e8b90_m_FUN_004e8b90_0(env: &mut Env, this_: u32, argument: i32) -> i32 {
    let mut target: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return g004e8b90_vdisp_1(env, target);
    __pc = 1;
    }
    3 => {
    __pc = if (target != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    target = g004e8b90_vdisp_2(env, this_, argument);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004e8b90_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g004e8b90_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
