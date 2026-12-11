pub fn g0074a020_m_FUN_0074a020_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>(this_ + 36) as u32) >> ((13) as u32)) as u32) & (3 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
