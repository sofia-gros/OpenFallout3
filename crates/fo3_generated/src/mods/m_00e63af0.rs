pub fn g00e63af0_m_FUN_00e63af0_0(env: &mut Env, this_: u32, apPoint: u32, pLo: u32, pHi: u32) -> i32 {
    let mut t: f64 = 0.0;
    let mut result: i32 = 0;
    let mut t2: f64 = 0.0;
    let mut __pc: u32 = 12;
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
    return 4;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(pLo) as f64) >= (env.fix::<f32>(pHi) as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (t as f32);
    env.set_fix::<f32>(pHi, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((t as f64) < (env.fix::<f32>(pHi) as f64)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = 2;
    result = __t2;
    __pc = 3;
    }
    7 => {
    let __t3 = (t2 as f32);
    env.set_fix::<f32>(pLo, __t3);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>(pLo) as f64) < (t2 as f64)) { 7 } else { 6 };
    }
    9 => {
    t2 = ((t as f64) + (env.g::<f64>(120) as f64));
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>(pLo) as f64) < (t as f64)) { 5 } else { 9 };
    }
    11 => {
    result = 1;
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}
