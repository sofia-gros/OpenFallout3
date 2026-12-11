pub fn g00bc3050_fn_0(env: &mut Env, pkTarget: u32) -> bool {
    let mut pkRTTI: u32 = 0;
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
    __pc = if (pkRTTI == env.obj_base(2, 8)) { 4 } else { 3 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if (!(pkRTTI != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    pkRTTI = g00bc3050_vdisp_1(env, pkTarget);
    __pc = 7;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if (!(pkTarget != PTR_NULL)) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00bc3050_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
