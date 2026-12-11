pub fn g004e6a90_m_FUN_004e6a90_0(env: &mut Env, this_: u32, set: bool) -> () {
    let mut f: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((f as u32) | (262144 as u32));
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((f as u32) & ((!262144 as u32) as u32));
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if set { 1 } else { 2 };
    }
    4 => {
    f = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
