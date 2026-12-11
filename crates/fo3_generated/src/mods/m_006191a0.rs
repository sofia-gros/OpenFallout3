pub fn g006191a0_m_FUN_0061e200_1(env: &mut Env, this_: u32) -> u32 {
    let mut index: i32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((this_ + 276) + ((((index as i32) - (1 as i32)) as u32) * 4));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((index as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<u32>((this_ + 276) + ((9 as u32) * 4));
    __pc = 3;
    }
    5 => {
    __pc = if ((index as i32) >= (10 as i32)) { 4 } else { 3 };
    }
    6 => {
    index = ((index) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if ((index as i32) < (10 as i32)) { 9 } else { 5 };
    }
    8 => {
    __pc = 5;
    }
    9 => {
    __pc = if (!(env.fix::<u32>((this_ + 276) + ((index as u32) * 4)) != PTR_NULL)) { 8 } else { 6 };
    }
    10 => {
    let __t1 = 0;
    index = __t1;
    __pc = 7;
    }
    11 => {
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g006191a0_fn_0(env: &mut Env) -> i32 {
    let mut p: u32 = 0;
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
    return (g006191a0_m_FUN_0061e200_1(env, p) as i32);
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && (env.fix::<u8>(p + 0) != 0)) { 2 } else { 1 };
    }
    4 => {
    p = env.gptr(208);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
