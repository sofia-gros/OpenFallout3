pub fn g0056cc60_m_FUN_0056cc60_0(env: &mut Env, this_: u32, mask: u32, enabled: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 4) as u32) | (mask as u32));
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 4) as u32) & ((!mask) as u32));
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
