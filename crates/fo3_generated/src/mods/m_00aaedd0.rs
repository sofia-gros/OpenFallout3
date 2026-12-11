pub fn g00aaedd0_m_FUN_00aaedd0_0(env: &mut Env, this_: u32) -> f32 {
    let mut result: f32 = 0.0;
    let mut lo: f32 = 0.0;
    let mut hi: f32 = 0.0;
    let mut __pc: u32 = 7;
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
    let __t1 = env.g::<f32>(102);
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_add((env.g::<f32>(105) as f64), env.x87_mul(env.x87_sub((env.g::<f32>(104) as f64), (env.g::<f32>(105) as f64)), env.x87_div(env.x87_sub((env.g::<f32>(103) as f64), (lo as f64)), env.x87_sub((hi as f64), (lo as f64))))) as f32);
    result = __t2;
    __pc = 1;
    }
    4 => {
    hi = 1.0f32;
    __pc = 3;
    }
    5 => {
    lo = 0.0f32;
    __pc = 4;
    }
    6 => {
    __pc = if env.fix::<bool>(this_ + 184) { 2 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
