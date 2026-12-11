pub fn g0070c940_m_FUN_0070c940_0(env: &mut Env, this_: u32, flag: bool) -> bool {
    let mut __pc: u32 = 6;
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
    __pc = if (((env.fix::<i32>(this_ + 252) as i32) == (2 as i32)) || ((env.fix::<i32>(this_ + 252) as i32) == (1 as i32))) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 1;
    }
    5 => {
    __pc = if ((((env.fix::<i32>(this_ + 252) as i32) == (2 as i32)) || ((env.fix::<i32>(this_ + 252) as i32) == (1 as i32))) || ((env.fix::<i32>(this_ + 252) as i32) == (6 as i32))) { 4 } else { 1 };
    }
    6 => {
    __pc = if flag { 3 } else { 5 };
    }
    _ => { break; }
    }
    }
    return false;
}
