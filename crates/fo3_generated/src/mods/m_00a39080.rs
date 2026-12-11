pub fn g00a39080_m_FUN_00a39080_0(env: &mut Env, this_: u32, piValue: u32) -> i16 {
    let mut holder: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<i16>(4);
    __pc = 0;
    }
    2 => {
    return (0 as i16);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(holder + 8) as i32) == (env.fix::<i32>(piValue) as i32)) { 2 } else { 1 };
    }
    4 => {
    holder = env.fix::<u32>(this_ + 44);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
