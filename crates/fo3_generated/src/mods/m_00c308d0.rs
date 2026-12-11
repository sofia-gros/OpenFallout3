pub fn g00c308d0_m_FUN_00c308d0_0(env: &mut Env, this_: u32, usStartIndex: u16) -> () {
    let mut us: u16 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = usStartIndex;
    env.set_fix::<u16>(this_ + 80, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u16>(this_ + 8);
    env.set_fix::<u16>(this_ + 80, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if ((usStartIndex as u16) <= (env.fix::<u16>(this_ + 8) as u16)) { 1 } else { 2 };
    }
    4 => {
    let __t3 = us;
    us = ((__t3) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((us as u16) < (env.fix::<u16>(this_ + 80) as u16)) { 6 } else { 3 };
    }
    6 => {
    __pc = 4;
    }
    7 => {
    let __t4 = usStartIndex;
    us = __t4;
    __pc = 5;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00c308d0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
