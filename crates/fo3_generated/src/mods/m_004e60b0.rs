pub fn g004e60b0_m_Vector1121_2(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<f32>(this_ + 0, (((env.fix::<f32>(source + 0) as f64) * (0.1428767293691635f64 as f64)) as f32));
    env.set_fix::<f32>(this_ + 4, (((env.fix::<f32>(source + 4) as f64) * (0.1428767293691635f64 as f64)) as f32));
    env.set_fix::<f32>(this_ + 8, (((env.fix::<f32>(source + 8) as f64) * (0.1428767293691635f64 as f64)) as f32));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g004e60b0_m_FUN_004e60b0_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g004e60b0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
