pub fn g00422840_m_FUN_00422840_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u8>(this_ + 13);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
