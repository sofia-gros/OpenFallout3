pub fn g00ba1f20_m_GetLevel_1(env: &mut Env, this_: u32) -> f32 {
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

pub fn g00ba1f20_m_FUN_00ba1f20_0(env: &mut Env, this_: u32, mut level: f32) -> i16 {
    let mut index: i16 = 0;
    let mut size: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return index;
    __pc = 0;
    }
    2 => {
    index = ((index) - 1);
    __pc = 1;
    }
    3 => {
    __pc = if ((index as i32) == (size as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.x87_to_i64(((((1.0f64 as f64) - (level as f64)) as f64) * (size as f64))) as i16);
    index = __t1;
    __pc = 3;
    }
    5 => {
    size = (env.fix::<u16>(this_ + 100) as i32);
    __pc = 4;
    }
    6 => {
    let __t2 = g00ba1f20_m_GetLevel_1(env, this_);
    level = __t2;
    __pc = 5;
    }
    7 => {
    __pc = if ((level as f64) == (-(1.0f32 as f64))) { 6 } else { 5 };
    }
    8 => {
    index = (0 as i16);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
