pub fn g004d3430_m_FUN_004d3430_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 68) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
