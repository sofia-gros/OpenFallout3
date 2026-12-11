pub fn g00ca4780_m_FUN_00ca4780_0(env: &mut Env, this_: u32, a1: u32) -> u32 {
    let mut pSearchEntries: u32 = 0;
    let mut iIndex: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((pSearchEntries + ((iIndex as u32) * 8)) + 4);
    __pc = 0;
    }
    2 => {
    iIndex = ((a1 as u32) >> ((20) as u32));
    __pc = 1;
    }
    3 => {
    pSearchEntries = env.fix::<u32>(this_ + 136);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
