pub fn g00c4edf0_m_FUN_00c4edf0_0(env: &mut Env, this_: u32, a1: i32, abFlag: bool) -> bool {
    let mut flag: i32 = 0;
    let mut r: i32 = 0;
    let mut __pc: u32 = 7;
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
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((r as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    r = g00c4edf0_vdisp_1(env, env.fix::<u32>(this_ + 0), a1, 4, flag);
    __pc = 3;
    }
    5 => {
    let __t1 = 1;
    flag = __t1;
    __pc = 4;
    }
    6 => {
    __pc = if abFlag { 5 } else { 4 };
    }
    7 => {
    flag = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00c4edf0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
