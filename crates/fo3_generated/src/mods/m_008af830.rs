pub fn g008af830_m_MakeUnitLength_0(env: &mut Env, this_: u32) -> () {
    let mut fNorm: f32 = 0.0;
    let mut fScale: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (fScale as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (fScale as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (fScale as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (fScale as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    fScale = (env.x87_div((1.0f32 as f64), ((((fNorm as f64)).sqrt() as f32) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    fNorm = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))), env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(this_ + 12) as f64))) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
