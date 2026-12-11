pub fn g00837410_fn_1(env: &mut Env, fValue: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (fValue).abs();
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00837410_m_SnapSmallComponentsToZero_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((g00837410_fn_1(env, env.fix::<f32>(this_ + 0)) as f64) <= (env.g::<f32>(10) as f64)) && ((env.fix::<f32>(this_ + 0) as f64) != (0.0f32 as f64))) { 1 } else { 0 };
    }
    3 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if (((g00837410_fn_1(env, env.fix::<f32>(this_ + 12)) as f64) <= (env.g::<f32>(10) as f64)) && ((env.fix::<f32>(this_ + 12) as f64) != (0.0f32 as f64))) { 3 } else { 2 };
    }
    5 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 4;
    }
    6 => {
    __pc = if (((g00837410_fn_1(env, env.fix::<f32>(this_ + 8)) as f64) <= (env.g::<f32>(10) as f64)) && ((env.fix::<f32>(this_ + 8) as f64) != (0.0f32 as f64))) { 5 } else { 4 };
    }
    7 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 6;
    }
    8 => {
    __pc = if (((g00837410_fn_1(env, env.fix::<f32>(this_ + 4)) as f64) <= (env.g::<f32>(10) as f64)) && ((env.fix::<f32>(this_ + 4) as f64) != (0.0f32 as f64))) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}
