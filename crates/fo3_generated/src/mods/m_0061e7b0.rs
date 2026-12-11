pub fn g0061e7b0_m_FUN_0061e7b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut now: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return now;
    __pc = 0;
    }
    2 => {
    let __t1 = (!env.fix::<bool>(this_ + 32));
    env.set_fix::<bool>(this_ + 32, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = now;
    env.set_fix::<u32>(this_ + 28, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((((now as u32) - (env.fix::<u32>(this_ + 28) as u32)) as u32) > (500 as u32)) { 3 } else { 1 };
    }
    5 => {
    now = env.g::<u32>(77);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
