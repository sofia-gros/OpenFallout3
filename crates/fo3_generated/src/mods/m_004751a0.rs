pub fn g004751a0_fn_1(env: &mut Env, mut day: u16, month: u16) -> u16 {
    let mut d: u16 = 0;
    let mut m: u16 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return day;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (m as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = ((day as u16) + (env.cell::<u16>(7, ((i as u32) * 2) as usize) as u16));
    day = __t1;
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    6 => {
    let __t3 = d;
    day = __t3;
    __pc = 5;
    }
    7 => {
    let __t4 = (((env.cell::<u16>(7, ((m as u32) * 2) as usize) as i32) - (1 as i32)) as u16);
    d = __t4;
    __pc = 6;
    }
    8 => {
    __pc = if ((day as u16) >= (env.cell::<u16>(7, ((m as u32) * 2) as usize) as u16)) { 7 } else { 6 };
    }
    9 => {
    let __t5 = (11 as u16);
    m = __t5;
    __pc = 8;
    }
    10 => {
    __pc = if ((month as i32) > (12 as i32)) { 9 } else { 8 };
    }
    11 => {
    m = month;
    __pc = 10;
    }
    12 => {
    d = day;
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g004751a0_m_FUN_004751a0_0(env: &mut Env, this_: u32, first: i32, second: i32, extra: i16) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = extra;
    env.set_fix::<i16>(this_ + 2, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (g004751a0_fn_1(env, (first as u16), (second as u16)) as i16);
    env.set_fix::<i16>(this_ + 0, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
