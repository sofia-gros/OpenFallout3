pub fn g006a8d30_m_FUN_006a8d30_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>(source + 8) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>(source + 4) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(source + 0) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
