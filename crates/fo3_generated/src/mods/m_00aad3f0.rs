pub fn g00aad3f0_m_FUN_00aad3f0_0(env: &mut Env, this_: u32, object: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00aad3f0_vdisp_1(env, env.fix::<u32>(this_ + 196), object);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00aad3f0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
