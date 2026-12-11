pub fn g006c6fd0_m_Empty_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((!(env.fix::<u32>(this_ + 4) != PTR_NULL)) && (!(env.fix::<u32>(this_ + 0) != PTR_NULL)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006c6fd0_m_FUN_006c6fd0_0(env: &mut Env, this_: u32, key: u32) -> u16 {
    let mut index: u32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u16);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    index = ((index) + 1);
    let _ = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 7 } else { 1 };
    }
    4 => {
    return (index as u16);
    __pc = 2;
    }
    5 => {
    __pc = if (key == env.fix::<u32>(node + 0)) { 4 } else { 2 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if g006c6fd0_m_Empty_1(env, node) { 6 } else { 5 };
    }
    8 => {
    node = this_;
    __pc = 3;
    }
    9 => {
    index = (0 as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}
