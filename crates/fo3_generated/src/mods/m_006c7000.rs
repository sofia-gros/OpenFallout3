pub fn g006c7000_m_FUN_006c7000_0(env: &mut Env, this_: u32, index: u16) -> u32 {
    let mut current: u16 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 8;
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
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if ((node != PTR_NULL) && ((env.fix::<u32>(node + 4) != PTR_NULL) || (env.fix::<u32>(node + 0) != PTR_NULL))) { 6 } else { 1 };
    }
    4 => {
    current = ((current) + 1);
    __pc = 2;
    }
    5 => {
    return env.fix::<u32>(node + 0);
    __pc = 4;
    }
    6 => {
    __pc = if ((current as u16) == (index as u16)) { 5 } else { 4 };
    }
    7 => {
    node = this_;
    __pc = 3;
    }
    8 => {
    current = (0 as u16);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
