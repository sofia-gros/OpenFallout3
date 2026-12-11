pub fn g00a463e0_m_GetElementAt_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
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
    return env.fix::<u32>(env.fix::<u32>(p + 4) + ((index as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && ((index as u32) < (env.fix::<u16>(p + 10) as u32))) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 44);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
