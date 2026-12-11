pub fn g00774600_m_GetNth_1(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut item: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 10;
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
    __pc = if (item != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    i = ((i) + 1);
    __pc = 2;
    }
    4 => {
    let __t1 = env.fix::<u32>(item + 4);
    item = __t1;
    __pc = 3;
    }
    5 => {
    return env.fix::<u32>(item + 0);
    __pc = 4;
    }
    6 => {
    __pc = if ((i as u32) == (index as u32)) { 5 } else { 4 };
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if (!(env.fix::<u32>(item + 0) != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    i = (0 as u32);
    __pc = 2;
    }
    10 => {
    item = this_;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00774600_m_FUN_00774600_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00774600_m_GetNth_1(env, (this_ + 1392), index);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
