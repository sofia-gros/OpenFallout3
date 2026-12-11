pub fn g006cae00_m_FUN_006cae00_0(env: &mut Env, this_: u32, idx: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.fix::<u32>(this_ + 20) + ((((idx as u32) - (env.fix::<u32>(this_ + 8) as u32)) as u32) * 8)) + 0);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>((env.fix::<u32>(this_ + 4) + ((idx as u32) * 8)) + 0);
    __pc = 1;
    }
    3 => {
    __pc = if ((idx as u32) < (env.fix::<u32>(this_ + 8) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
