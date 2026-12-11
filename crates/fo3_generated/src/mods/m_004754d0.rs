pub fn g004754d0_m_FUN_004754d0_0(env: &mut Env, this_: u32, s: u32) -> i32 {
    let mut dist: f32 = 0.0;
    let mut __pc: u32 = 7;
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
    __pc = if ((dist as f64) >= (env.fix::<f32>(this_ + 12) as f64)) { 2 } else { 1 };
    }
    4 => {
    return 2;
    __pc = 3;
    }
    5 => {
    __pc = if ((dist as f64) <= (-(env.fix::<f32>(this_ + 12) as f64))) { 4 } else { 3 };
    }
    6 => {
    let __t1 = (env.x87_sub((dist as f64), (env.fix::<f32>(s + 12) as f64)) as f32);
    dist = __t1;
    __pc = 5;
    }
    7 => {
    dist = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(s + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(s + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(s + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
