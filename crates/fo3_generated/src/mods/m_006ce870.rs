pub fn g006ce870_m_FUN_006ce870_0(env: &mut Env, this_: u32, key: u32, unused: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((key as u32) % (env.fix::<u32>(this_ + 4) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
