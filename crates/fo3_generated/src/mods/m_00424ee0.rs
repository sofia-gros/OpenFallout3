pub fn g00424ee0_m_FUN_00424ee0_0(env: &mut Env, this_: u32) -> bool {
    let mut receiver: u32 = 0;
    let mut __pc: u32 = 4;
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
    return g00424ee0_vdisp_1(env, receiver);
    __pc = 1;
    }
    3 => {
    __pc = if (receiver != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    receiver = env.fix::<u32>(this_ + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00424ee0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
