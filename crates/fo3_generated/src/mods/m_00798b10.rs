pub fn g00798b10_m_FUN_00798b10_0(env: &mut Env, this_: u32, a: i32, b: i32) -> i8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00798b10_vdisp_1(env, env.fix::<u32>(this_ + 132), a, b);
    __pc = 0;
    }
    2 => {
    return (0 as i8);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 132) == 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00798b10_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> i8 {
    let __v = env.fix::<u32>(obj);

    0
}
