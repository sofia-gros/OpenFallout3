pub fn g005a3b30_m_FUN_005a3b30_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 28) as u32) | (1048576 as u32));
    env.set_fix::<u32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 28) as u32) & ((!1048576) as u32));
    env.set_fix::<u32>(this_ + 28, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
