pub fn g004229f0_m_FUN_004229f0_0(env: &mut Env, this_: u32, set: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(this_ + 24) as i32) | (512 as i32)) as u16);
    env.set_fix::<u16>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u16>(this_ + 24) as i32) & ((!512) as i32)) as u16);
    env.set_fix::<u16>(this_ + 24, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if set { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
