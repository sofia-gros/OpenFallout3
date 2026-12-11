pub fn g008bef20_m_IsTargetOfType_0(env: &mut Env, this_: u32, pkTarget: u32) -> bool {
    let mut pkRTTI: u32 = 0;
    let mut __pc: u32 = 8;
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
    __pc = if (pkRTTI != PTR_NULL) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(pkRTTI + 4);
    pkRTTI = __t1;
    __pc = 2;
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if (pkRTTI == env.obj_base(4, 8)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (pkRTTI != PTR_NULL) { 5 } else { 1 };
    }
    7 => {
    pkRTTI = g008bef20_vdisp_1(env, pkTarget);
    __pc = 6;
    }
    8 => {
    __pc = if (pkTarget != PTR_NULL) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g008bef20_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
