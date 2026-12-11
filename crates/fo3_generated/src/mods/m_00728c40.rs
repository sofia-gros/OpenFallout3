pub fn g00728c40_m_FUN_00728c40_0(env: &mut Env, this_: u32, index: u32) -> u32 {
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
    return (env.fix::<u32>(env.fix::<u32>(this_ + 56) + 16) + ((index as u32) * 16));
    __pc = 1;
    }
    3 => {
    __pc = if ((index as u32) < (env.fix::<u32>(env.fix::<u32>(this_ + 56) + 8) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
