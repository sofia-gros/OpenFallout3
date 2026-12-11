pub fn g00aaf880_m_FUN_00aaf880_0(env: &mut Env, this_: u32) -> bool {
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
    __pc = if ((env.fix::<u32>(this_ + 44) != PTR_NULL) && (g00aaf880_vdisp_1(env, env.fix::<u32>(this_ + 44)) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00aaf880_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
