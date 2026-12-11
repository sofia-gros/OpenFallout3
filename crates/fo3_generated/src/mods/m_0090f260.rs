pub fn g0090f260_m_GetValueByIndex_0(env: &mut Env, this_: u32, a1: u32) -> i32 {
    let mut pSearchEntries: u32 = 0;
    let mut iIndex: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>(pSearchEntries + 36) + ((((iIndex as i32) * (3 as i32)) as u32) * 4));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if ((iIndex as i32) >= ((env.fix::<u16>(pSearchEntries + 16) as i32) as i32)) { 2 } else { 1 };
    }
    4 => {
    iIndex = (((a1 as u32) >> ((24) as u32)) as i32);
    __pc = 3;
    }
    5 => {
    pSearchEntries = env.fix::<u32>(this_ + 116);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
