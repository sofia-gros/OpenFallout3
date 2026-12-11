pub fn g00c4ee40_m_FUN_00c4ee40_0(env: &mut Env, this_: u32, code: i32, enabled: u8) -> bool {
    let mut flag: i32 = 0;
    let mut result: i32 = 0;
    let mut __pc: u32 = 8;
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
    __pc = if ((result as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = g00c4ee40_vdisp_1(env, env.fix::<u32>(this_ + 0), code, 4, flag);
    result = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = 1;
    flag = __t2;
    __pc = 4;
    }
    6 => {
    __pc = if (enabled != 0) { 5 } else { 4 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    flag = 0;
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00c4ee40_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
