pub fn g0093d830_fn_1(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ({ let __a = a; let __b = b; let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0093d830_m_FUN_0093d830_0(env: &mut Env, this_: u32, pcName: u32) -> u32 {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 4) as i32)) { 5 } else { 1 };
    }
    4 => {
    return ((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 4);
    __pc = 2;
    }
    5 => {
    __pc = if ((g0093d830_fn_1(env, env.fix::<u32>((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 0), pcName) as i32) == (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
