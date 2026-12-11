pub fn g004d31f0_m_FUN_004d31f0_0(env: &mut Env, this_: u32) -> u32 {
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
    return g004d31f0_vdisp_1(env, this_);
    __pc = 1;
    }
    3 => {
    __pc = if (this_ != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004d31f0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
