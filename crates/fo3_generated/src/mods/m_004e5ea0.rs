pub fn g004e5ea0_m_FUN_004e5ea0_0(env: &mut Env, this_: u32, target: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (g004e5ea0_vdisp_1(env, target, this_) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (target != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004e5ea0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u8 {
    let __v = env.fix::<u32>(obj);

    0
}
