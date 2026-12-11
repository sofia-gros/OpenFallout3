pub fn g00477880_m_FUN_00477880_0(env: &mut Env, this_: u32, m: u32, v: u32) -> () {
    let mut px: f32 = 0.0;
    let mut py: f32 = 0.0;
    let mut pz: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((m + 32) + 0) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((m + 32) + 4) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((m + 32) + 8) as f64), (pz as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((m + 16) + 0) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((m + 16) + 4) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((m + 16) + 8) as f64), (pz as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((m + 0) + 0) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((m + 0) + 4) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((m + 0) + 8) as f64), (pz as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    pz = env.fix::<f32>(v + 8);
    __pc = 4;
    }
    6 => {
    py = env.fix::<f32>(v + 4);
    __pc = 5;
    }
    7 => {
    px = env.fix::<f32>(v + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
