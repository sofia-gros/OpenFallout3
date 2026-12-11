pub fn g00d55a90_m_FUN_00d55a90_0(env: &mut Env, this_: u32, a1: i32, a2: i32) -> i32 {
    let mut self_: u32 = 0;
    let mut i: i32 = 0;
    let mut off: i32 = 0;
    let mut pGroup: u32 = 0;
    let mut iChildIndex: i32 = 0;
    let mut r: i32 = 0;
    let mut limit: i32 = 0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 192;
    __pc = 0;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(self_ + 92) as i32)) { 18 } else { 1 };
    }
    3 => {
    let __t1 = ((off as i32) + (64 as i32));
    off = __t1;
    __pc = 2;
    }
    4 => {
    i = ((i) + 1);
    __pc = 3;
    }
    5 => {
    iChildIndex = ((iChildIndex) + 1);
    __pc = 6;
    }
    6 => {
    __pc = if ((iChildIndex as i32) < (env.fix::<i32>(pGroup + 20) as i32)) { 15 } else { 4 };
    }
    7 => {
    return (-1);
    __pc = 5;
    }
    8 => {
    __pc = if (((r as i32) < (0 as i32)) || ((r as i32) > (limit as i32))) { 7 } else { 5 };
    }
    9 => {
    let __t2 = 512;
    limit = __t2;
    __pc = 8;
    }
    10 => {
    let __t3 = 464;
    limit = __t3;
    __pc = 8;
    }
    11 => {
    let __t4 = 416;
    limit = __t4;
    __pc = 8;
    }
    12 => {
    __pc = if (((env.fix::<u8>(pGroup + 25) as i32) == (0 as i32)) && ((env.fix::<u8>(pGroup + 24) as i32) != (0 as i32))) { 10 } else { 11 };
    }
    13 => {
    __pc = if (((env.fix::<u8>(pGroup + 24) as i32) == (0 as i32)) && ((env.fix::<u8>(pGroup + 25) as i32) == (0 as i32))) { 9 } else { 12 };
    }
    14 => {
    __pc = 13;
    }
    15 => {
    r = g00d55a90_vdisp_1(env, env.fix::<u32>(env.fix::<u32>(pGroup + 16) + ((iChildIndex as u32) * 4)), a1, 256);
    __pc = 14;
    }
    16 => {
    iChildIndex = 0;
    __pc = 6;
    }
    17 => {
    let __t5 = (env.ptr_add((pGroup as u32), (off as i64)) as u32);
    pGroup = __t5;
    __pc = 16;
    }
    18 => {
    pGroup = env.fix::<u32>(self_ + 88);
    __pc = 17;
    }
    19 => {
    off = 0;
    __pc = 18;
    }
    20 => {
    __pc = if ((env.fix::<i32>(self_ + 92) as i32) > (0 as i32)) { 19 } else { 1 };
    }
    21 => {
    i = 0;
    __pc = 20;
    }
    22 => {
    self_ = (this_ as u32);
    __pc = 21;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00d55a90_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
