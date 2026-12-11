pub fn g00b6c1a0_m_FUN_00b6c1a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(q + 8);
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (q == 0) { 2 } else { 1 };
    }
    4 => {
    q = g00b6c1a0_vdisp_1(env, p, 0);
    __pc = 3;
    }
    5 => {
    return (0 as u32);
    __pc = 4;
    }
    6 => {
    __pc = if (p == 0) { 5 } else { 4 };
    }
    7 => {
    p = g00b6c1a0_vdisp_2(env, this_);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00b6c1a0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00b6c1a0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
