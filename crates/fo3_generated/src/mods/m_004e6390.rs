pub fn g004e6390_m_FUN_004e6390_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 3;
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
    __pc = if (((env.fix::<u8>(this_ + 1453) as i32) != (0 as i32)) || ((env.fix::<u8>(this_ + 1451) as i32) != (0 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
