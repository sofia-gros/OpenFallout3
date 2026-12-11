pub fn g0072f8c0_m_FUN_0072f8c0_0(env: &mut Env, this_: u32, a: i32, b: i32) -> i32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 7;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(result + 8);
    __pc = 1;
    }
    3 => {
    __pc = if (result != 0) { 2 } else { 1 };
    }
    4 => {
    result = g0072f8c0_vdisp_1(env, this_, a, b);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0072f8c0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
