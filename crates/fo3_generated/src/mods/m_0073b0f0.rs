pub fn g0073b0f0_m_FUN_0073b0f0_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((g0073b0f0_vdisp_1(env, this_) as i32) != (0 as i32))) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0073b0f0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
