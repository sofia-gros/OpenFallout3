pub fn g00aa2d60_m_FUN_00aa2d60_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 16);
    __pc = 0;
    }
    2 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 33, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
