pub fn g004e69d0_m_FUN_004e69d0_0(env: &mut Env, this_: u32) -> u8 {
    let mut value: u8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u8);
    __pc = 0;
    }
    2 => {
    return value;
    __pc = 1;
    }
    3 => {
    let __t1 = (((value as i32) & (1 as i32)) as u8);
    value = __t1;
    __pc = 2;
    }
    4 => {
    value = (((env.fix::<u32>(this_ + 8) as u32) >> ((8) as u32)) as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) != (28 as i32)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
