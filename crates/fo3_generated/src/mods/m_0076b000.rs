pub fn g0076b000_m_GetNext_2(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 4);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0076b000_m_GetKey_3(env: &mut Env, this_: u32) -> i8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i8>(this_ + 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0076b000_m_GetItem_4(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0076b000_m_FUN_0076a910_1(env: &mut Env, this_: u32, key: i8) -> u32 {
    let mut modifier: u32 = 0;
    let mut current: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return modifier;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 12) + 0) + ((env.cell::<i32>(68, ((key as u32) * 4) as usize) as u32) * 4));
    modifier = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((current != PTR_NULL) && (g0076b000_m_GetItem_4(env, current) != 0)) && (!(modifier != PTR_NULL))) { 7 } else { 1 };
    }
    4 => {
    let __t2 = g0076b000_m_GetNext_2(env, current);
    current = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = item;
    modifier = __t3;
    __pc = 4;
    }
    6 => {
    __pc = if ((item != PTR_NULL) && ((g0076b000_m_GetKey_3(env, item) as i8) == (key as i8))) { 5 } else { 4 };
    }
    7 => {
    item = g0076b000_m_GetItem_4(env, current);
    __pc = 6;
    }
    8 => {
    current = this_;
    __pc = 3;
    }
    9 => {
    __pc = if ((env.fix::<u32>(this_ + 12) != PTR_NULL) && ((env.cell::<i32>(68, ((key as u32) * 4) as usize) as i32) < (73 as i32))) { 2 } else { 8 };
    }
    10 => {
    modifier = (0 as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0076b000_m_FUN_0076b000_0(env: &mut Env, this_: u32, k: i32) -> f32 {
    let mut r: f32 = 0.0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(p + 4);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (p != PTR_NULL) { 2 } else { 3 };
    }
    5 => {
    p = (g0076b000_m_FUN_0076a910_1(env, this_, (k as i8)) as u32);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
