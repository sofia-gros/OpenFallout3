pub fn g00a76d40_fn_0(env: &mut Env, pThis: u32, arg1: i32, kSrcFmt: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (g00a76d40_vdisp_1(env, pThis, kSrcFmt) || g00a76d40_vdisp_2(env, pThis, kSrcFmt)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a76d40_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g00a76d40_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
