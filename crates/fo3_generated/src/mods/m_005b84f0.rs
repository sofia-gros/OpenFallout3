pub fn g005b84f0_m_FUN_005b84f0_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 204) + ((index as u32) * 16));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((index as u32) >= (((env.fix::<u32>(this_ + 168) as u32) * (env.fix::<u32>(this_ + 168) as u32)) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
