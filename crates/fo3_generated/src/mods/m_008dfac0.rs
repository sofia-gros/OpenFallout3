pub fn g008dfac0_m_IsBit1_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((env.fix::<u32>(this_ + 48) as u32) >> ((1) as u32)) as u8) as i32) & (1 as i32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g008dfac0_m_GetNode_2(env: &mut Env, this_: u32, idx: i32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<u32>(this_ + 168) as u32) > ((idx as u32) as u32)) { env.fix::<u32>(env.fix::<u32>(this_ + 164) + ((idx as u32) * 4)) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008dfac0_m_FUN_008dfac0_0(env: &mut Env, this_: u32) -> bool {
    let mut res: bool = false;
    let mut i: i32 = 0;
    let mut info: u32 = 0;
    let mut n3: u32 = 0;
    let mut n2: u32 = 0;
    let mut n1: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return res;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 560) as i32)) { 10 } else { 1 };
    }
    4 => {
    let __t1 = ((((n3 != PTR_NULL) && (!g008dfac0_m_IsBit1_1(env, n3))) || ((n2 != PTR_NULL) && (!g008dfac0_m_IsBit1_1(env, n2)))) || ((n1 != PTR_NULL) && (!g008dfac0_m_IsBit1_1(env, n1))));
    res = __t1;
    __pc = 2;
    }
    5 => {
    n1 = g008dfac0_m_GetNode_2(env, this_, (env.fix::<i16>(info + 20) as i32));
    __pc = 4;
    }
    6 => {
    n2 = g008dfac0_m_GetNode_2(env, this_, (env.fix::<i16>(info + 22) as i32));
    __pc = 5;
    }
    7 => {
    n3 = g008dfac0_m_GetNode_2(env, this_, (env.fix::<i16>(info + 24) as i32));
    __pc = 6;
    }
    8 => {
    info = env.fix::<u32>((env.fix::<u32>(this_ + 556) + ((i as u32) * 208)) + 0);
    __pc = 7;
    }
    9 => {
    __pc = 1;
    }
    10 => {
    __pc = if res { 9 } else { 8 };
    }
    11 => {
    i = 0;
    __pc = 3;
    }
    12 => {
    res = false;
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return false;
}
