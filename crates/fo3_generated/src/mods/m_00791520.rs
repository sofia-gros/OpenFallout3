pub fn g00791520_m_FUN_00791520_0(env: &mut Env, this_: u32) -> i32 {
    let mut size: i32 = 0;
    let mut n: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return size;
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if ((n != PTR_NULL) && ((env.fix::<u32>(n + 4) != PTR_NULL) || (env.fix::<u32>(n + 0) != PTR_NULL))) { 6 } else { 1 };
    }
    4 => {
    let __t1 = ((size as i32) + (((g00791520_vdisp_1(env, i) as i32) + (1 as i32)) as i32));
    size = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if g00791520_vdisp_2(env, i) { 4 } else { 2 };
    }
    6 => {
    i = (env.fix::<u32>(n + 0) as u32);
    __pc = 5;
    }
    7 => {
    n = (this_ + 96);
    __pc = 3;
    }
    8 => {
    let __t4 = env.fix::<u32>(n + 4);
    n = __t4;
    __pc = 9;
    }
    9 => {
    __pc = if ((n != PTR_NULL) && ((env.fix::<u32>(n + 4) != PTR_NULL) || (env.fix::<u32>(n + 0) != PTR_NULL))) { 12 } else { 7 };
    }
    10 => {
    let __t3 = ((size as i32) + (((g00791520_vdisp_1(env, i) as i32) + (1 as i32)) as i32));
    size = __t3;
    __pc = 8;
    }
    11 => {
    __pc = if g00791520_vdisp_2(env, i) { 10 } else { 8 };
    }
    12 => {
    i = (env.fix::<u32>(n + 0) as u32);
    __pc = 11;
    }
    13 => {
    n = (this_ + 88);
    __pc = 9;
    }
    14 => {
    size = 2;
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00791520_vdisp_1(env: &mut Env, obj: u32) -> u16 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00791520_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
