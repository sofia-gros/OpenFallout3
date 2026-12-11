pub fn g00a2ec10_m_Vec4_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00a2ec10_fn_0(env: &mut Env, a: u32, b: u32, dst: u32, src: u32) -> f32 {
    let d: u32 = env.alloc(16);
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(dst + 0) as f64), (env.fix::<f32>(d + 0) as f64)), env.x87_mul((env.fix::<f32>(dst + 4) as f64), (env.fix::<f32>(d + 4) as f64))), env.x87_mul((env.fix::<f32>(dst + 8) as f64), (env.fix::<f32>(d + 8) as f64))) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(src + 12);
    env.set_fix::<f32>(dst + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(src + 8);
    env.set_fix::<f32>(dst + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(src + 4);
    env.set_fix::<f32>(dst + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(src + 0);
    env.set_fix::<f32>(dst + 0, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t7);
    __pc = 7;
    }
    9 => {
    g00a2ec10_m_Vec4_1(env, d);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
