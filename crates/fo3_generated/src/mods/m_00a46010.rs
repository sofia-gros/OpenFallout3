pub fn g00a46010_fn_1(env: &mut Env, a: u32, b: u32) -> i32 {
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

pub fn g00a46010_m_FUN_00a46010_0(env: &mut Env, this_: u32, key: u32) -> i32 {
    let mut index: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as i32) < (env.fix::<i32>(env.fix::<u32>(this_ + 28) + 20) as i32)) { 5 } else { 1 };
    }
    4 => {
    return index;
    __pc = 2;
    }
    5 => {
    __pc = if ((g00a46010_fn_1(env, ((env.fix::<u32>(this_ + 32) + ((index as u32) * 48)) as u32), (key as u32)) as i32) == (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    index = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
