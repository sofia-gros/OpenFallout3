pub fn g00e9e860_m_FUN_00e9e860_0(env: &mut Env, this_: u32) -> () {
    let mut iIndex: u32 = 0;
    let mut p: u32 = 0;
    let mut n: u16 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 14, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((n as u16) < (env.fix::<u16>(this_ + 14) as u16)) { 4 } else { 2 };
    }
    4 => {
    let __t3 = n;
    n = ((__t3) + 1);
    let __t4 = n;
    n = ((__t4) + 1);
    let __t5 = (0 as u32);
    env.set_fix::<u32>(((env.fix::<u32>(this_ + 8) + ((__t4 as u32) * 4)) as u32), __t5);
    __pc = 3;
    }
    5 => {
    __pc = if ((n as u16) < (env.fix::<u16>(this_ + 14) as u16)) { 4 } else { 2 };
    }
    6 => {
    n = (0 as u16);
    __pc = 5;
    }
    7 => {
    iIndex = ((iIndex) + 1);
    __pc = if ((((iIndex) + 1) as u32) < (env.fix::<u16>(this_ + 14) as u32)) { 10 } else { 6 };
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if (p != 0) { 8 } else { 7 };
    }
    10 => {
    p = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((iIndex as u32) * 4));
    __pc = 9;
    }
    11 => {
    __pc = if ((iIndex as u32) < (env.fix::<u16>(this_ + 14) as u32)) { 10 } else { 6 };
    }
    12 => {
    iIndex = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}

pub fn g00e9e860_vdisp_1(env: &mut Env, obj: u32, a0: u8) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
