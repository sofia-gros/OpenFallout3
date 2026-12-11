pub fn g00576ab0_m_FUN_00576ab0_0(env: &mut Env, this_: u32) -> f32 {
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut ar: f32 = 0.0;
    let mut br: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return 1.0f32;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<f32>(this_ + 116) as f64) > (a as f64)) && ((env.fix::<f32>(this_ + 116) as f64) < (ar as f64))) { 2 } else { 1 };
    }
    4 => {
    return (env.x87_div(env.x87_sub((br as f64), (env.fix::<f32>(this_ + 116) as f64)), env.x87_sub((br as f64), (ar as f64))) as f32);
    __pc = 3;
    }
    5 => {
    __pc = if (((env.fix::<f32>(this_ + 116) as f64) >= (ar as f64)) && ((env.fix::<f32>(this_ + 116) as f64) <= (br as f64))) { 4 } else { 3 };
    }
    6 => {
    return (env.x87_div(env.x87_sub((env.fix::<f32>(this_ + 116) as f64), (b as f64)), env.x87_sub((a as f64), (b as f64))) as f32);
    __pc = 5;
    }
    7 => {
    __pc = if (((env.fix::<f32>(this_ + 116) as f64) <= (a as f64)) && ((env.fix::<f32>(this_ + 116) as f64) >= (b as f64))) { 6 } else { 5 };
    }
    8 => {
    return 0.0f32;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<f32>(this_ + 116) as f64) > (180.0f32 as f64)) { 8 } else { 7 };
    }
    10 => {
    br = (((180.0f64 as f64) - (b as f64)) as f32);
    __pc = 9;
    }
    11 => {
    ar = (((180.0f64 as f64) - (a as f64)) as f32);
    __pc = 10;
    }
    12 => {
    b = (env.x87_sub((env.fix::<f32>(this_ + 92) as f64), (env.fix::<f32>(this_ + 96) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    a = env.fix::<f32>(this_ + 92);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
