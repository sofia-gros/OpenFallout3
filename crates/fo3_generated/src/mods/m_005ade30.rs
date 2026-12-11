pub fn g005ade30_m_Empty_1(env: &mut Env, this_: u32) -> bool {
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

pub fn g005ade30_m_FUN_005ae470_2(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (({ let __a = (other as u32); let __b = (this_ as u32); let __n = 28 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) != 0) { true } else { false });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005ade30_m_FUN_005ade30_0(env: &mut Env, this_: u32, mut right: u32) -> bool {
    let mut left: u32 = 0;
    let mut __pc: u32 = 11;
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
    __pc = if ((left != PTR_NULL) && (!g005ade30_m_Empty_1(env, left))) { 2 } else { 1 };
    }
    4 => {
    __pc = if ((right != PTR_NULL) && (!g005ade30_m_Empty_1(env, right))) { 10 } else { 3 };
    }
    5 => {
    let __t1 = env.fix::<u32>(left + 4);
    left = __t1;
    __pc = 4;
    }
    6 => {
    let __t2 = env.fix::<u32>(right + 4);
    right = __t2;
    __pc = 5;
    }
    7 => {
    return true;
    __pc = 6;
    }
    8 => {
    __pc = if g005ade30_m_FUN_005ae470_2(env, env.fix::<u32>(left + 0), env.fix::<u32>(right + 0)) { 7 } else { 6 };
    }
    9 => {
    return true;
    __pc = 8;
    }
    10 => {
    __pc = if ((!(left != PTR_NULL)) || g005ade30_m_Empty_1(env, left)) { 9 } else { 8 };
    }
    11 => {
    left = this_;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
