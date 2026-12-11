pub fn g0070c9a0_m_FUN_0070c9a0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i32>(this_ + 252) as i32) == (1 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
