pub fn g00e463b0_m_FUN_00e463b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<u32>(this_ + 12) as u32) & (4294967294 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
