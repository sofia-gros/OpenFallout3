pub fn g00bae370_m_FUN_00bae370_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(p + ((6 as u32) * 4));
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((((180.0f64 as f64) * (env.fix::<f32>(p + ((6 as u32) * 4)) as f64)) as f64) * (env.fix::<f32>(this_ + 24) as f64)) as f32);
    env.set_fix::<f32>(this_ + 36, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((((8.0f64 as f64) * (env.fix::<f32>(p + ((6 as u32) * 4)) as f64)) as f64) * (env.fix::<f32>(this_ + 28) as f64)) as f32);
    env.set_fix::<f32>(this_ + 32, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(p + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 28, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(p + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 24, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
