pub fn g00519cc0_m_Head_1(env: &mut Env, this_: u32) -> u32 {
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

pub fn g00519cc0_m_FUN_00519cc0_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut node: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(node + 0);
    __pc = 0;
    }
    2 => {
    __pc = if (((node != PTR_NULL) && ((env.fix::<u32>(node + 4) != PTR_NULL) || (env.fix::<u32>(node + 0) != PTR_NULL))) && ((current as u32) < (index as u32))) { 4 } else { 1 };
    }
    3 => {
    current = ((current) + 1);
    __pc = 2;
    }
    4 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 3;
    }
    5 => {
    current = (1 as u32);
    __pc = 2;
    }
    6 => {
    node = g00519cc0_m_Head_1(env, this_);
    __pc = 5;
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((index as u32) > (env.fix::<u32>(this_ + 44) as u32)) { 7 } else { 6 };
    }
    9 => {
    return (0 as u32);
    __pc = 8;
    }
    10 => {
    __pc = if (!(index != 0)) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
