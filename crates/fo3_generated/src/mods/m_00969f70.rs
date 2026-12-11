pub fn g00969f70_m_QBool_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i8>(this_ + 0, ((b) as i8));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00969f70_fn_0(env: &mut Env, a: u32, b: u32) -> u32 {
    let delta: u32 = env.alloc(16);
    let mut dot: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00969f70_m_QBool_1(env, __ctor_tmp_2, false); __ctor_tmp_2 };
    __pc = 0;
    }
    2 => {
    return { let __ctor_tmp_3: u32 = env.alloc(1); g00969f70_m_QBool_1(env, __ctor_tmp_3, true); __ctor_tmp_3 };
    __pc = 1;
    }
    3 => {
    __pc = if ((dot as f64) > (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    dot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(a + 20) as f64), (env.fix::<f32>(delta + 4) as f64)), env.x87_mul((env.fix::<f32>(a + 16) as f64), (env.fix::<f32>(delta + 0) as f64))), env.x87_mul((env.fix::<f32>(a + 24) as f64), (env.fix::<f32>(delta + 8) as f64))) as f32);
    __pc = 3;
    }
    5 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(delta + 8, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(delta + 4, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(delta + 0, __t3);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if (((env.fix::<i32>(a + 36) as i32) == (1 as i32)) && ((env.fix::<i32>(b + 36) as i32) != (1 as i32))) { 8 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
