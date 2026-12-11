pub fn g004e6bc0_m_FUN_004e6bc0_0(env: &mut Env, this_: u32) -> i8 {
    let mut inner: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return g004e6bc0_vdisp_1(env, inner);
    __pc = 1;
    }
    3 => {
    __pc = if (inner != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    inner = env.fix::<u32>(this_ + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004e6bc0_vdisp_1(env: &mut Env, obj: u32) -> i8 {
    let __v = env.fix::<u32>(obj);

    0
}
