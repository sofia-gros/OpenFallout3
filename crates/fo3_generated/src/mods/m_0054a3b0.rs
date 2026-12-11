pub fn g0054a3b0_m_Empty_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((!(env.fix::<u32>(this_ + 4) != PTR_NULL)) && (!(env.fix::<u32>(this_ + 0) != PTR_NULL)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0054a3b0_m_Get_2(env: &mut Env, this_: u32, index: i32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>((this_ + 0) + ((index as u32) * 4));
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((index as u32) as u32) <= (11 as u32)) { 2 } else { 1 };
    }
    4 => {
    result = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0054a3b0_m_FUN_0054a3b0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut index: i8 = 0;
    let mut left: u32 = 0;
    let mut right: u32 = 0;
    let mut __pc: u32 = 17;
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
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as i32) < (12 as i32)) { 14 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((left != PTR_NULL) || (right != PTR_NULL)) { 4 } else { 2 };
    }
    6 => {
    __pc = if ((left != PTR_NULL) && (!g0054a3b0_m_Empty_1(env, left))) { 12 } else { 5 };
    }
    7 => {
    let __t1 = env.fix::<u32>(right + 4);
    right = __t1;
    __pc = 6;
    }
    8 => {
    let __t2 = env.fix::<u32>(left + 4);
    left = __t2;
    __pc = 7;
    }
    9 => {
    return true;
    __pc = 8;
    }
    10 => {
    __pc = if (((env.fix::<u8>(env.fix::<u32>(left + 0) + 4) as u8) != (env.fix::<u8>(env.fix::<u32>(right + 0) + 4) as u8)) || ((env.fix::<u32>(env.fix::<u32>(left + 0) + 0) as u32) != (env.fix::<u32>(env.fix::<u32>(right + 0) + 0) as u32))) { 9 } else { 8 };
    }
    11 => {
    return true;
    __pc = 10;
    }
    12 => {
    __pc = if ((!(right != PTR_NULL)) || g0054a3b0_m_Empty_1(env, right)) { 11 } else { 10 };
    }
    13 => {
    right = g0054a3b0_m_Get_2(env, other, (index as i32));
    __pc = 6;
    }
    14 => {
    left = g0054a3b0_m_Get_2(env, this_, (index as i32));
    __pc = 13;
    }
    15 => {
    index = (0 as i8);
    __pc = 3;
    }
    16 => {
    return true;
    __pc = 15;
    }
    17 => {
    __pc = if (!(other != PTR_NULL)) { 16 } else { 15 };
    }
    _ => { break; }
    }
    }
    return false;
}
