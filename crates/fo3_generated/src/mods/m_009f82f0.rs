pub fn g009f82f0_m_transformPos_1(env: &mut Env, this_: u32, in_: u32, out: u32) -> () {
    let mut ix: f32 = 0.0;
    let mut iy: f32 = 0.0;
    let mut iz: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(out + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 8) as f64), (iy as f64)), env.x87_mul((env.fix::<f32>((this_ + 0) + 8) as f64), (ix as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 8) as f64), (iz as f64))), (env.fix::<f32>((this_ + 48) + 8) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 4) as f64), (iy as f64)), env.x87_mul((env.fix::<f32>((this_ + 0) + 4) as f64), (ix as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 4) as f64), (iz as f64))), (env.fix::<f32>((this_ + 48) + 4) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 0) as f64), (iy as f64)), env.x87_mul((env.fix::<f32>((this_ + 0) + 0) as f64), (ix as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 0) as f64), (iz as f64))), (env.fix::<f32>((this_ + 48) + 0) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t4);
    __pc = 3;
    }
    5 => {
    iz = env.fix::<f32>(in_ + 8);
    __pc = 4;
    }
    6 => {
    iy = env.fix::<f32>(in_ + 4);
    __pc = 5;
    }
    7 => {
    ix = env.fix::<f32>(in_ + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g009f82f0_fn_0(env: &mut Env, c: u32, outA: u32, outB: u32, p: u32) -> () {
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
