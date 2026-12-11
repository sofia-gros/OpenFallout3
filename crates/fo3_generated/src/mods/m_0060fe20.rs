pub fn g0060fe20_m_Clear_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g0060fe20_m_FUN_0060fe20_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
