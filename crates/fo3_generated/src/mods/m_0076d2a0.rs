pub fn g0076d2a0_m_FUN_0076d2a0_0(env: &mut Env, this_: u32) -> () {
    let mut one: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 1712) as u32) + (one as u32));
    env.set_fix::<u32>(this_ + 1712, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (one as u8);
    env.set_fix::<u8>(this_ + 1588, __t2);
    __pc = 1;
    }
    3 => {
    one = (1 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
