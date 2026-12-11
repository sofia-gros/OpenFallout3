pub fn g0054a8d0_m_HasFlag6_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 60) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0054a8d0_m_FUN_0054a8d0_0(env: &mut Env, this_: u32) -> bool {
    let mut result: bool = false;
    let mut __pc: u32 = 5;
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
    let __t1 = false;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((!g0054a8d0_m_HasFlag6_1(env, this_)) && (!(env.fix::<u32>(this_ + 52) != 0))) { 2 } else { 1 };
    }
    4 => {
    __pc = if ((env.fix::<u8>(this_ + 4) as i32) == (43 as i32)) { 3 } else { 1 };
    }
    5 => {
    result = true;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
