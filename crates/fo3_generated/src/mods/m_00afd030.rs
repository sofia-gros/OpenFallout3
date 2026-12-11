pub fn g00afd030_m_FUN_00afd030__0(env: &mut Env, this_: u32, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 108);
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 120);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u32>(b + 32) as u32) & (16384 as u32)) as u32) > (0 as u32)) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<i32>(this_ + 116);
    __pc = 3;
    }
    5 => {
    __pc = if ((b != PTR_NULL) && ((((env.fix::<u32>(b + 32) as u32) & (4096 as u32)) as u32) > (0 as u32))) { 4 } else { 3 };
    }
    6 => {
    return env.fix::<i32>(this_ + 112);
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<i32>(a + 188) != 0) { 6 } else { 5 };
    }
    _ => { break; }
    }
    }
    return 0;
}
