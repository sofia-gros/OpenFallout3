pub fn g0089eb20_fn_0(env: &mut Env, pcPath: u32) -> () {
    let mut uiLen: u32 = 0;
    let mut bLastWasSeparator: bool = false;
    let mut uiDest: u32 = 0;
    let mut ui: u32 = 0;
    let mut c: i8 = 0;
    let mut bSeparator: bool = false;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>((pcPath + ((uiDest as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    let __t6 = ui;
    ui = ((__t6) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((ui as u32) < (uiLen as u32)) { 11 } else { 1 };
    }
    4 => {
    let __t2 = uiDest;
    uiDest = ((__t2) + 1);
    __pc = 2;
    }
    5 => {
    let __t3 = bSeparator;
    bLastWasSeparator = __t3;
    __pc = 4;
    }
    6 => {
    let __t4 = c;
    env.set_fix::<i8>((pcPath + ((uiDest as u32) * 1)), __t4);
    __pc = 5;
    }
    7 => {
    __pc = if (((!bSeparator) || (!bLastWasSeparator)) || ((ui as u32) <= (1 as u32))) { 6 } else { 2 };
    }
    8 => {
    bSeparator = ((c as i8) == (env.g::<i8>(26) as i8));
    __pc = 7;
    }
    9 => {
    let __t5 = env.g::<i8>(26);
    c = __t5;
    __pc = 8;
    }
    10 => {
    __pc = if ((c as i8) == (env.g::<i8>(27) as i8)) { 9 } else { 8 };
    }
    11 => {
    c = env.fix::<i8>(pcPath + ((ui as u32) * 1));
    __pc = 10;
    }
    12 => {
    ui = (0 as u32);
    __pc = 3;
    }
    13 => {
    uiDest = (0 as u32);
    __pc = 12;
    }
    14 => {
    bLastWasSeparator = false;
    __pc = 13;
    }
    15 => {
    uiLen = (env.fix_strlen(pcPath) as u32);
    __pc = 14;
    }
    16 => {
    return;
    __pc = 15;
    }
    17 => {
    __pc = if (!(pcPath != PTR_NULL)) { 16 } else { 15 };
    }
    _ => { break; }
    }
    }
}
