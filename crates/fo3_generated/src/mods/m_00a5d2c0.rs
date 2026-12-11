pub fn g00a5d2c0_m_FUN_00a5d2c0_0(env: &mut Env, this_: u32, kCloning: u32) -> u32 {
    let mut pkClone: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pkClone;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    pkClone = g00a5d2c0_vdisp_2(env, this_, kCloning);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a5d2c0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a5d2c0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
