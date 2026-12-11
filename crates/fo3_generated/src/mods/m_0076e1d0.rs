pub fn g0076e1d0_m_FUN_0076e1d0_0(env: &mut Env, this_: u32, value: u8) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if false { 11 } else { 1 };
    }
    3 => {
    return g0076e1d0_vdisp_1(env, this_, 1);
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if (env.fix::<u8>(this_ + 1767) != 0) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (env.fix::<u8>(this_ + 1766) != 0) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (env.fix::<u8>(this_ + 1764) != 0) { 8 } else { 7 };
    }
    10 => {
    __pc = 1;
    }
    11 => {
    __pc = if (value != 0) { 10 } else { 9 };
    }
    12 => {
    let __t1 = value;
    env.set_fix::<u8>(this_ + 1765, __t1);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}

pub fn g0076e1d0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
