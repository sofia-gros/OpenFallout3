pub fn g004e8fe0_m_FUN_004e8fe0_0(env: &mut Env, this_: u32) -> bool {
    let mut flags: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((((flags as u8) as i32) & (1 as i32)) != 0) { 2 } else { 1 };
    }
    4 => {
    let __t1 = ((flags as u32) >> ((23) as u32));
    flags = __t1;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) == (28 as i32)) { 4 } else { 1 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if (((flags as u32) & (2080 as u32)) != 0) { 6 } else { 5 };
    }
    8 => {
    flags = env.fix::<u32>(this_ + 8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}
