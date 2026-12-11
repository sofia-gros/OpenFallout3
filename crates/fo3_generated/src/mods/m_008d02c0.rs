pub fn g008d02c0_m_UpdateInterpBool_0(env: &mut Env, this_: u32, mut fTime: f32, pkInterpTarget: u32, bValue: u32) -> bool {
    let mut __pc: u32 = 10;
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
    let __t1 = env.g::<u8>(2);
    env.set_fix::<u8>(this_ + 48, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = false;
    env.set_fix::<bool>(bValue, __t2);
    __pc = 2;
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<bool>(bValue)) as u8);
    env.set_fix::<u8>(this_ + 48, __t3);
    __pc = 4;
    }
    6 => {
    __pc = if g008d02c0_vdisp_1(env, env.fix::<u32>(this_ + 24), fTime, pkInterpTarget, bValue) { 5 } else { 3 };
    }
    7 => {
    return false;
    __pc = 6;
    }
    8 => {
    __pc = if ((fTime as f64) == (env.g::<f32>(3) as f64)) { 7 } else { 6 };
    }
    9 => {
    let __t4 = env.fix::<f32>(this_ + 32);
    fTime = __t4;
    __pc = 8;
    }
    10 => {
    __pc = if (((env.fix::<u32>(this_ + 12) as u32) & (1 as u32)) != 0) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g008d02c0_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: u32, a2: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
