pub fn g004e7df0_m_FUN_004e7df0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if g004e7df0_vdisp_1(env, this_) { false } else { true });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g004e7df0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
