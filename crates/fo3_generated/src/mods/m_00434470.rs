pub fn g00434470_m_FUN_00434470_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 160) + ((index as u32) * 4));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u16>(this_ + 166) as u32) <= (index as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
