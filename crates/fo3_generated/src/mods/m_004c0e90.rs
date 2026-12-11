pub fn g004c0e90_m_FUN_004c0e90_0(env: &mut Env, this_: u32, other: u32, scale: u32) -> f32 {
    let d: u32 = env.alloc(12);
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    r = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(d + 0) as f64), (env.fix::<f32>(d + 0) as f64)), env.x87_mul((env.fix::<f32>(d + 4) as f64), (env.fix::<f32>(d + 4) as f64))), env.x87_mul((env.fix::<f32>(d + 8) as f64), (env.fix::<f32>(d + 8) as f64))) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(scale + 8) as f64), (env.fix::<f32>(d + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(scale + 4) as f64), (env.fix::<f32>(d + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(scale + 0) as f64), (env.fix::<f32>(d + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (env.x87_sub((env.fix::<f32>((other + 0) + 8) as f64), (env.fix::<f32>((this_ + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (env.x87_sub((env.fix::<f32>((other + 0) + 4) as f64), (env.fix::<f32>((this_ + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (env.x87_sub((env.fix::<f32>((other + 0) + 0) as f64), (env.fix::<f32>((this_ + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t6);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    return 3.402823466e+38f32;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<i32>(this_ + 12) as i32) != (env.fix::<i32>(other + 12) as i32)) { 10 } else { 9 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
