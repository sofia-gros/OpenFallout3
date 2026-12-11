pub fn g009e1a70_m_FUN_008d2970_1(env: &mut Env, this_: u32, t: u32, v: u32) -> () {
    let mut dx: f32 = 0.0;
    let mut dy: f32 = 0.0;
    let mut dz: f32 = 0.0;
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
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 32) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((t + 32) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((t + 32) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 16) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((t + 16) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((t + 16) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 0) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((t + 0) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((t + 0) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    dz = (env.x87_sub((env.fix::<f32>(v + 8) as f64), (env.fix::<f32>((t + 48) + 8) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    dy = (env.x87_sub((env.fix::<f32>(v + 4) as f64), (env.fix::<f32>((t + 48) + 4) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    dx = (env.x87_sub((env.fix::<f32>(v + 0) as f64), (env.fix::<f32>((t + 48) + 0) as f64)) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g009e1a70_m_FUN_009e1a70_0(env: &mut Env, this_: u32, kTransformA: u32, kTransformB: u32, kVector: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
