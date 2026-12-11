pub fn g0076fbe0_fn_2(env: &mut Env) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u8>(513);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0076fbe0_m_FUN_0076fbe0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (!g0076fbe0_vdisp_3(env, env.fix::<u32>(this_ + 96), true)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g0076fbe0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0076fbe0_vdisp_3(env: &mut Env, obj: u32, a0: bool) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
