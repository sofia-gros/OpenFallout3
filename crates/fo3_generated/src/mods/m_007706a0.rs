pub fn g007706a0_m_FUN_007706a0_0(env: &mut Env, this_: u32) -> u32 {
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
    return env.fix::<u32>(env.fix::<u32>(this_ + 2328) + 16);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 2328) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
