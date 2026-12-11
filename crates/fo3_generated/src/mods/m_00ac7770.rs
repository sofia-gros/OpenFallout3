pub fn g00ac7770_m_IsTargetOfType_0(env: &mut Env, this_: u32) -> bool {
    let mut pkTarget: u32 = 0;
    let mut pkRTTI: u32 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = env.fix::<u32>(pkRTTI + 4);
    pkRTTI = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (pkRTTI != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (pkRTTI == (env.obj_base(0, 4) as u32)) { 4 } else { 2 };
    }
    6 => {
    pkRTTI = g00ac7770_vdisp_1(env, pkTarget);
    __pc = 3;
    }
    7 => {
    return false;
    __pc = 6;
    }
    8 => {
    __pc = if (!(pkTarget != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    pkTarget = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00ac7770_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
