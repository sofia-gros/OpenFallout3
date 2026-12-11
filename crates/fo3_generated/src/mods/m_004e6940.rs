pub fn g004e6940_m_FUN_004e6940_0(env: &mut Env, this_: u32) -> u8 {
    let mut r: u8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = (((r as i32) & (1 as i32)) as u8);
    r = __t1;
    __pc = 1;
    }
    3 => {
    r = (((env.fix::<u32>(this_ + 8) as u32) >> ((9) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    return (0 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) != (30 as i32)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
