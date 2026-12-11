pub fn g004e6a40_m_FUN_004e6a40_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut flags: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((flags as u32) | (1048576 as u32 as u32));
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((flags as u32) & ((!1048576 as u32) as u32));
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    4 => {
    flags = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    5 => {
    __pc = if (!g004e6a40_vdisp_1(env, this_)) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g004e6a40_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
