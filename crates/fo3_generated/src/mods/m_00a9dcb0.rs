pub fn g00a9dcb0_m_FUN_00a9dcb0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 5;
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
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 240) != 0) || (env.fix::<u32>(this_ + 248) != 0)) { 2 } else { 1 };
    }
    4 => {
    return 2;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(this_ + 236) != 0) || (env.fix::<u32>(this_ + 244) != 0)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
