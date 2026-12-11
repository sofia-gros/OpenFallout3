pub fn g0090cdf0_m_FUN_0090cdf0_0(env: &mut Env, this_: u32) -> i32 {
    let mut t: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 488);
    __pc = 1;
    }
    3 => {
    __pc = if (((t as i32) == (6 as i32)) || ((t as i32) == (7 as i32))) { 2 } else { 1 };
    }
    4 => {
    t = env.fix::<u8>(this_ + 216);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
