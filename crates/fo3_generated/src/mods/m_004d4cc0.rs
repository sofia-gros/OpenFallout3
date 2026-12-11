pub fn g004d4cc0_m_FUN_004d4cc0_0(env: &mut Env, this_: u32, bit: i32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (((((1 as i32) << ((bit) as u32)) as i32) & (env.fix::<i8>(env.fix::<u32>(this_ + 68) + 8) as i32)) != 0) { 2 } else { 1 };
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 68) != 0) { 3 } else { 1 };
    }
    5 => {
    __pc = if (!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
