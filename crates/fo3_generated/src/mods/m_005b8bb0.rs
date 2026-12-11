pub fn g005b8bb0_m_FUN_005b8bb0_0(env: &mut Env, this_: u32, index: u16) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 92) + ((index as u32) * 8));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
