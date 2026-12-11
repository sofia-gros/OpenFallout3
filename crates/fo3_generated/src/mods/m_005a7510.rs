pub fn g005a7510_m_SetNotFlag_1(env: &mut Env, this_: u32, bit: u32, off: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 28) as u32) | (((1 as u32) << ((bit) as u32)) as u32));
    env.set_fix::<u32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 28) as u32) & ((!((1 as u32) << ((bit) as u32))) as u32));
    env.set_fix::<u32>(this_ + 28, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (!off) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g005a7510_m_GetNotFlag_2(env: &mut Env, this_: u32, bit: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((!((env.fix::<u32>(this_ + 28) as u32) >> ((bit) as u32))) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005a7510_m_SetFlag_3(env: &mut Env, this_: u32, bit: u32, on: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 28) as u32) | (((1 as u32) << ((bit) as u32)) as u32));
    env.set_fix::<u32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 28) as u32) & ((!((1 as u32) << ((bit) as u32))) as u32));
    env.set_fix::<u32>(this_ + 28, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if on { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g005a7510_m_GetFlag_4(env: &mut Env, this_: u32, bit: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 28) as u32) >> ((bit) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005a7510_m_SetFlag2_5(env: &mut Env, this_: u32, bit: u32, on: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(this_ + 34) as u32) | (((1 as u32) << ((bit) as u32)) as u32)) as u16);
    env.set_fix::<u16>(this_ + 34, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u16>(this_ + 34) as u32) & ((!((1 as u32) << ((bit) as u32))) as u32)) as u16);
    env.set_fix::<u16>(this_ + 34, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if on { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g005a7510_m_GetFlag2_6(env: &mut Env, this_: u32, bit: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u16>(this_ + 34) as u32) >> ((bit) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005a7510_m_FUN_005a7510_0(env: &mut Env, this_: u32, src: u32) -> () {
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t1 = env.fix::<i32>(src + 72);
    env.set_fix::<i32>(this_ + 72, __t1);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    _ => { break; }
    }
    }
}
