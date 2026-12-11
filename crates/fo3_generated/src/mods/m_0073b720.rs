pub fn g0073b720_m_FUN_0073b720_0(env: &mut Env, this_: u32, index: u32, value: u32, enabled: u8, extra: u32) -> () {
    let mut slot: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = extra;
    env.set_fix::<u32>(slot + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (enabled != 0);
    env.set_fix::<bool>(slot + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = value;
    env.set_fix::<u32>(slot + 0, __t3);
    __pc = 2;
    }
    4 => {
    slot = ((this_ + 780) + ((index as u32) * 12));
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
