pub fn g005169f0_m_Head_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 68);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g005169f0_m_FUN_005169f0_0(env: &mut Env, this_: u32, id: u32) -> bool {
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u32>(item + 12) as u32) == (id as u32)) { 4 } else { 2 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if (!(item != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    item = env.fix::<u32>(node + 0);
    __pc = 7;
    }
    9 => {
    node = g005169f0_m_Head_1(env, env.fix::<u32>(this_ + 0));
    __pc = 3;
    }
    10 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 9 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
