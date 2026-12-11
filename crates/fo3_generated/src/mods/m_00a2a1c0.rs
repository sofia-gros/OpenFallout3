pub fn g00a2a1c0_m_FUN_00a2a1c0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i32>(this_ + 16) as i32) & (7 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
