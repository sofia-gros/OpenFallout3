pub fn g006cd9c0_m_FUN_006cd9c0_0(env: &mut Env, this_: u32) -> i32 {
    let mut node: u32 = 0;
    let mut value: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((value as i32) != ((-1) as i32)) { value } else { env.fix::<i32>(node + 336) });
    __pc = 0;
    }
    2 => {
    value = env.fix::<i32>(node + 56);
    __pc = 1;
    }
    3 => {
    node = env.fix::<u32>(this_ + 260);
    __pc = 2;
    }
    4 => {
    return env.fix::<i32>(this_ + 268);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u8>((env.gptr(14) as u32) + 12) != 0) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
