pub fn g00a4faa0_fn_0(env: &mut Env, pkInterpolator: u32, usIndex: u16) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00a4faa0_vdisp_1(env, (pkInterpolator as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a4faa0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
