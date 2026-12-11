pub fn g0057ad20_m_FUN_0057ad20_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) | (16 as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 28, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.fix::<u32>(this_ + 280) as u32) & ((!16) as u32));
    env.set_fix::<u32>(this_ + 280, __t3);
    __pc = 0;
    }
    4 => {
    __pc = if enabled { 2 } else { 3 };
    }
    _ => { break; }
    }
    }
}
