pub fn g004d3ee0_m_FUN_004d3ee0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i32>(this_ + 128) as i32) != (0 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
