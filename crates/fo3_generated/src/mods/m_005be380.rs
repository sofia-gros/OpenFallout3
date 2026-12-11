pub fn g005be380_m_Priority_1(env: &mut Env, this_: u32) -> u16 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 12) as u32) >> ((13) as u32)) as u32) & (7 as u32)) as u16);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005be380_m_FUN_005be380_0(env: &mut Env, this_: u32, partition: u32) -> u32 {
    let mut result: u32 = 0;
    let mut i: u32 = 0;
    let mut priority: u16 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(partition + 56) as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = (priority as u32);
    result = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((result as u32) <= (priority as u32)) { 4 } else { 2 };
    }
    6 => {
    priority = g005be380_m_Priority_1(env, (env.fix::<u32>(this_ + 60) + ((env.fix::<u16>((env.fix::<u32>(partition + 52) + ((i as u32) * 12)) + 0) as u32) * 16)));
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    8 => {
    i = ((i) + 1);
    __pc = 9;
    }
    9 => {
    __pc = if ((i as u32) < (env.fix::<u32>(partition + 40) as u32)) { 12 } else { 7 };
    }
    10 => {
    let __t2 = (priority as u32);
    result = __t2;
    __pc = 8;
    }
    11 => {
    __pc = if ((result as u32) <= (priority as u32)) { 10 } else { 8 };
    }
    12 => {
    priority = g005be380_m_Priority_1(env, (env.fix::<u32>(this_ + 60) + ((env.fix::<u16>(env.fix::<u32>(partition + 36) + ((i as u32) * 2)) as u32) * 16)));
    __pc = 11;
    }
    13 => {
    i = (0 as u32);
    __pc = 9;
    }
    14 => {
    result = (0 as u32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}
