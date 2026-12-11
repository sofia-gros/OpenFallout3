pub fn g00ba1f80_m_GetCount_1(env: &mut Env, this_: u32) -> u16 {
    let mut value: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (value as u16);
    __pc = 0;
    }
    2 => {
    value = env.fix::<u32>(env.fix::<u32>(this_ + 0) + 192);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00ba1f80_m_GetLod_2(env: &mut Env, this_: u32) -> f32 {
    let mut level: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return level;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 52) + 16);
    level = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(env.fix::<u32>(this_ + 0) + 20);
    level = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 52) != PTR_NULL) { 2 } else { 3 };
    }
    5 => {
    level = ((-(1.0f32 as f64)) as f32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00ba1f80_m_FUN_00ba1f80_0(env: &mut Env, this_: u32, mut lod: f32) -> u16 {
    let mut level: u16 = 0;
    let mut count: i32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return level;
    __pc = 0;
    }
    2 => {
    level = ((level) - 1);
    __pc = 1;
    }
    3 => {
    __pc = if ((level as i32) == (count as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.x87_to_i64(env.x87_mul(env.x87_sub((1.0f32 as f64), (lod as f64)), env.r24((count) as f64))) as u16);
    level = __t1;
    __pc = 3;
    }
    5 => {
    count = ((g00ba1f80_m_GetCount_1(env, this_) as i32) + (1 as i32));
    __pc = 4;
    }
    6 => {
    level = ((level) - 1);
    __pc = 1;
    }
    7 => {
    __pc = if ((level as i32) == (count as i32)) { 6 } else { 1 };
    }
    8 => {
    let __t2 = (env.x87_to_i64(env.x87_mul(env.x87_sub((1.0f32 as f64), (lod as f64)), env.r24((count) as f64))) as u16);
    level = __t2;
    __pc = 7;
    }
    9 => {
    count = (g00ba1f80_m_GetCount_1(env, this_) as i32);
    __pc = 8;
    }
    10 => {
    __pc = if (env.g::<u8>(12) != 0) { 5 } else { 9 };
    }
    11 => {
    let __t3 = g00ba1f80_m_GetLod_2(env, this_);
    lod = __t3;
    __pc = 10;
    }
    12 => {
    __pc = if ((lod as f64) == (-(1.0f32 as f64))) { 11 } else { 10 };
    }
    13 => {
    level = (0 as u16);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0;
}
