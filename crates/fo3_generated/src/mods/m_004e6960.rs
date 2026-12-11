pub fn g004e6960_m_FUN_004e6960_0(env: &mut Env, this_: u32) -> bool {
    let mut bit: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (bit != 0);
    __pc = 0;
    }
    2 => {
    bit = (((((env.fix::<u32>(this_ + 8) as u32) >> ((9) as u32)) as u32) & (1 as u32)) as u8);
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) != (34 as i32)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return false;
}
