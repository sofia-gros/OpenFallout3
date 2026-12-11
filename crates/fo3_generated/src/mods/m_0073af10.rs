pub fn g0073af10_m_FUN_0073af10_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u8>(this_ + 48) as i32) >> ((5) as u32)) as i32) & (1 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
