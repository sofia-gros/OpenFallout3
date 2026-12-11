pub fn g00469050_m_Vector1186_1(env: &mut Env, this_: u32, input: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<f32>(this_ + 0, (((env.fix::<f32>(input + 0) as f64) * (0.1428767293691635f64 as f64)) as f32));
    env.set_fix::<f32>(this_ + 4, (((env.fix::<f32>(input + 4) as f64) * (0.1428767293691635f64 as f64)) as f32));
    env.set_fix::<f32>(this_ + 8, (((env.fix::<f32>(input + 8) as f64) * (0.1428767293691635f64 as f64)) as f32));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00469050_m_FUN_00469050_0(env: &mut Env, this_: u32, input: u32) -> () {
    let value: u32 = env.alloc(16);
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(value + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(value + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(value + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(value + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    g00469050_m_Vector1186_1(env, value, input);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
