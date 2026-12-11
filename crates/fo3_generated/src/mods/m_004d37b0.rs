pub fn g004d37b0_m_FUN_004d37b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(this_ + 192);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0) { 2 } else { 1 };
    }
    4 => {
    result = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
