pub fn g004e6af0_m_FUN_004e6af0_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut value: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((value as u32) | (32768 as u32));
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((value as u32) & (1048567 as u32));
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if enabled { 1 } else { 2 };
    }
    4 => {
    value = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
