pub fn g005ac3c0_m_IsEmpty_1(env: &mut Env, this_: u32) -> bool {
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

pub fn g005ac3c0_m_FUN_005ac3c0_0(env: &mut Env, this_: u32, rhs: u32) -> bool {
    let mut r: u32 = 0;
    let mut left: u32 = 0;
    let mut __pc: u32 = 13;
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
    __pc = if (r != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<u32>(left + 4);
    left = __t2;
    __pc = 5;
    }
    5 => {
    __pc = if (left != PTR_NULL) { 8 } else { 3 };
    }
    6 => {
    let __t1 = env.fix::<u32>(r + 4);
    r = __t1;
    __pc = 4;
    }
    7 => {
    return true;
    __pc = 6;
    }
    8 => {
    __pc = if ((((!(env.fix::<u32>(left + 0) != PTR_NULL)) || (!(r != PTR_NULL))) || (!(env.fix::<u32>(r + 0) != PTR_NULL))) || (env.fix::<u32>(left + 0) != env.fix::<u32>(r + 0))) { 7 } else { 6 };
    }
    9 => {
    left = this_;
    __pc = 5;
    }
    10 => {
    return true;
    __pc = 1;
    }
    11 => {
    __pc = if (!g005ac3c0_m_IsEmpty_1(env, r)) { 10 } else { 1 };
    }
    12 => {
    __pc = if (!g005ac3c0_m_IsEmpty_1(env, this_)) { 9 } else { 11 };
    }
    13 => {
    r = rhs;
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return false;
}
