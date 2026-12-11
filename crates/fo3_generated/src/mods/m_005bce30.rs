pub fn g005bce30_m_FUN_005bce30_0(env: &mut Env, this_: u32, other: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u32>(this_ + 0) as u32) == (env.fix::<u32>(other + 0) as u32)) && ((env.fix::<u16>(this_ + 4) as u16) == (env.fix::<u16>(other + 4) as u16))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
