pub fn g00e36360_m_GetLogicalSize_2(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 4);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00e36360_m_GetTotalHits_0(env: &mut Env, this_: u32) -> i32 {
    let mut iTotal: i32 = 0;
    let mut iNumWheels: i32 = 0;
    let mut i: u8 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return iTotal;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (iNumWheels as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = ((iTotal as i32) + (g00e36360_vdisp_1(env, this_, i) as i32));
    iTotal = __t1;
    __pc = 2;
    }
    5 => {
    i = (0 as u8);
    __pc = 3;
    }
    6 => {
    iNumWheels = g00e36360_m_GetLogicalSize_2(env, (this_ + 16));
    __pc = 5;
    }
    7 => {
    iTotal = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00e36360_vdisp_1(env: &mut Env, obj: u32, a0: u8) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
