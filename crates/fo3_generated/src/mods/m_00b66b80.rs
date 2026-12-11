pub fn g00b66b80_m_FUN_00b66b80_0(env: &mut Env, this_: u32) -> f32 {
    let mut ok: bool = false;
    let mut result: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 10;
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
    let __t1 = 1.0f32;
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    result = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = (env.x87_sub((1.0f32 as f64), ((if ((1.0f32 as f64) < (t as f64)) { 1.0f32 } else { t }) as f64)) as f32);
    result = __t3;
    __pc = 1;
    }
    5 => {
    t = (env.x87_div(env.x87_sub((env.fix::<f32>(this_ + 52) as f64), (env.g::<f32>(9) as f64)), env.x87_sub((env.g::<f32>(8) as f64), (env.g::<f32>(9) as f64))) as f32);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<f32>(this_ + 52) as f64) >= (env.g::<f32>(8) as f64)) { 3 } else { 5 };
    }
    7 => {
    __pc = if ((env.fix::<f32>(this_ + 52) as f64) < (env.g::<f32>(9) as f64)) { 2 } else { 6 };
    }
    8 => {
    __pc = if ok { 7 } else { 1 };
    }
    9 => {
    result = 1.0f32;
    __pc = 8;
    }
    10 => {
    ok = (((((env.fix::<u8>(this_ + 32) as u32) & (1 as u32)) as u32) > (0 as u32)) && ((env.g::<f32>(8) as f64) > (0.0f32 as f64)));
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
