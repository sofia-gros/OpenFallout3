pub fn g00a84c60_m_FUN_00a84c60_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 0, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
