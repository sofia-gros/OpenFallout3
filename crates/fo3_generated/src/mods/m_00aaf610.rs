pub fn g00aaf610_m_SetFlag_1(env: &mut Env, this_: u32, m: u32, b: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) | (m as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 48) as u32) & ((!m) as u32));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if b { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g00aaf610_m_Count_2(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00aaf610_m_FUN_00aaf610_0(env: &mut Env, this_: u32, idx: u32) -> bool {
    let mut i: u32 = 0;
    let mut sel: bool = false;
    let mut j: u32 = 0;
    let mut arr: u32 = 0;
    let mut __pc: u32 = 20;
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
    let __t1 = idx;
    env.set_fix::<u32>(this_ + 52, __t1);
    __pc = 2;
    }
    4 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 70) as u32)) { 14 } else { 3 };
    }
    6 => {
    let __t2 = j;
    j = ((__t2) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if ((j as u32) < (g00aaf610_m_Count_2(env, arr) as u32)) { 9 } else { 4 };
    }
    8 => {
    __pc = 6;
    }
    9 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(arr + 0) + ((j as u32) * 4)) != PTR_NULL) { 8 } else { 6 };
    }
    10 => {
    let __t3 = (0 as u32);
    j = __t3;
    __pc = 7;
    }
    11 => {
    let __t4 = true;
    sel = __t4;
    __pc = 10;
    }
    12 => {
    __pc = if ((i as u32) == (idx as u32)) { 11 } else { 10 };
    }
    13 => {
    __pc = if (arr != PTR_NULL) { 12 } else { 4 };
    }
    14 => {
    arr = env.fix::<u32>(env.fix::<u32>(this_ + 64) + ((i as u32) * 4));
    __pc = 13;
    }
    15 => {
    let __t6 = (0 as u32);
    i = __t6;
    __pc = 5;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    sel = false;
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    __pc = if ((((idx as i32) as i32) == ((-1) as i32)) || ((((idx as i32) as i32) > ((-1) as i32)) && ((idx as u32) < (env.fix::<u32>(this_ + 56) as u32)))) { 18 } else { 1 };
    }
    20 => {
    __pc = if (((env.fix::<u32>(this_ + 56) as u32) > (0 as u32)) && ((env.fix::<u32>(this_ + 52) as u32) != (idx as u32))) { 19 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
