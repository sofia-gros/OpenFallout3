pub fn g008d28e0_m_FUN_008d28e0_0(env: &mut Env, this_: u32, t: u32, v: u32) -> () {
    let mut vx: f32 = 0.0;
    let mut vy: f32 = 0.0;
    let mut vz: f32 = 0.0;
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
    let __t2 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 0) + 8) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((t + 16) + 8) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((t + 32) + 8) as f64), (vz as f64))), (env.fix::<f32>((t + 48) + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 0) + 4) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((t + 16) + 4) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((t + 32) + 4) as f64), (vz as f64))), (env.fix::<f32>((t + 48) + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((t + 0) + 0) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((t + 16) + 0) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((t + 32) + 0) as f64), (vz as f64))), (env.fix::<f32>((t + 48) + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    vz = env.fix::<f32>(v + 8);
    __pc = 4;
    }
    6 => {
    vy = env.fix::<f32>(v + 4);
    __pc = 5;
    }
    7 => {
    vx = env.fix::<f32>(v + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
