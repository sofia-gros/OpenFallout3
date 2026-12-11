pub fn g0090b080_m_FUN_0090b080_0(env: &mut Env, this_: u32, key: u32) -> u32 {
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 96) as i32)) { 5 } else { 1 };
    }
    4 => {
    return env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(this_ + 92) + ((i as u32) * 8)) + 0) + 8);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>((env.fix::<u32>(this_ + 92) + ((i as u32) * 8)) + 4) == (key + 16)) { 4 } else { 2 };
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
