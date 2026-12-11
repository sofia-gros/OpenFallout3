pub fn g00432c90_m_FUN_00432c90_0(env: &mut Env, this_: u32, set: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if set { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
