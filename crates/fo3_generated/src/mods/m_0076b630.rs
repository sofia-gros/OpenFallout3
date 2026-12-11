pub fn g0076b630_m_FUN_0076b630_0(env: &mut Env, this_: u32, mut delta: f32) -> i32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((delta as f64) <= (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = delta;
    env.set_fix::<f32>(this_ + 408, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(this_ + 408) as f64), (delta as f64)) as f32);
    delta = __t2;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
