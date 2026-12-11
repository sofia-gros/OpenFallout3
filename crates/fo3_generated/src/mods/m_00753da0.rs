pub fn g00753da0_m_FUN_00753da0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00753da0_vdisp_1(env, this_);
    __pc = 0;
    }
    2 => {
    return g00753da0_vdisp_2(env, this_);
    __pc = 1;
    }
    3 => {
    __pc = if (g00753da0_vdisp_2(env, this_) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00753da0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00753da0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
