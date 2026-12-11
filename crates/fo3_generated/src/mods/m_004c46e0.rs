pub fn g004c46e0_m_FUN_004c46e0_0(env: &mut Env, this_: u32, t: f32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_sub((env.g::<f32>(0) as f64), (t as f64)) > (env.fix::<f32>(this_ + 28) as f64));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.g::<f32>(51) as f64) > (t as f64)) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if (!env.fix::<bool>(this_ + 24)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
