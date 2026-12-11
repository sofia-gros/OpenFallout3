pub fn g00a5c570_m_FUN_00a5c570_0(env: &mut Env, this_: u32, pkRTTI: u32) -> u32 {
    let mut pkCtrl: u32 = 0;
    let mut pkR: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    __pc = if (pkCtrl != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(pkCtrl + 48);
    pkCtrl = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if (pkR != PTR_NULL) { 7 } else { 3 };
    }
    5 => {
    let __t2 = env.fix::<u32>(pkR + 4);
    pkR = __t2;
    __pc = 4;
    }
    6 => {
    return pkCtrl;
    __pc = 5;
    }
    7 => {
    __pc = if (pkR == pkRTTI) { 6 } else { 5 };
    }
    8 => {
    pkR = g00a5c570_vdisp_1(env, pkCtrl);
    __pc = 4;
    }
    9 => {
    pkCtrl = env.fix::<u32>(this_ + 12);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a5c570_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
