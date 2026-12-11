pub fn g004d33a0_m_FUN_004d33a0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 68);
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
