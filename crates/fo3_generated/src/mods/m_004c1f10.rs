pub fn g004c1f10_m_FUN_004c1f10_0(env: &mut Env, this_: u32) -> bool {
    let mut result: bool = false;
    let mut __pc: u32 = 4;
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
    let __t1 = (env.x87_sub((env.g::<f32>(0) as f64), (env.fix::<f32>(this_ + 20) as f64)) > (env.fix::<f32>(this_ + 28) as f64));
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (!((env.fix::<f32>(this_ + 28) as f64) == (0.0f32 as f64))) { 2 } else { 1 };
    }
    4 => {
    result = false;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
