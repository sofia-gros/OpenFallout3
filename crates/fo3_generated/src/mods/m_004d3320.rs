pub fn g004d3320_m_FUN_004d3320_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u8>(this_ + 36) as i32) | (1 as i32)) as u8);
    env.set_fix::<u8>(this_ + 36, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u8>(this_ + 36) as i32) & (254 as i32)) as u8);
    env.set_fix::<u8>(this_ + 36, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
