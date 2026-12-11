pub fn g00ba99a0_m_FUN_00ba99a0_0(env: &mut Env, this_: u32, angle: f32, axis: u32) -> () {
    let mut sine: f32 = 0.0;
    let mut cosine: f32 = 0.0;
    let mut complement: f32 = 0.0;
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (z as f64)), (z as f64)), (cosine as f64)) as f32);
    env.set_fix::<f32>(this_ + 32, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_sub(env.x87_mul(env.x87_mul((complement as f64), (y as f64)), (z as f64)), env.x87_mul((sine as f64), (x as f64))) as f32);
    env.set_fix::<f32>(this_ + 28, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (x as f64)), (z as f64)), env.x87_mul((sine as f64), (y as f64))) as f32);
    env.set_fix::<f32>(this_ + 24, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (y as f64)), (z as f64)), env.x87_mul((sine as f64), (x as f64))) as f32);
    env.set_fix::<f32>(this_ + 20, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (y as f64)), (y as f64)), (cosine as f64)) as f32);
    env.set_fix::<f32>(this_ + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_sub(env.x87_mul(env.x87_mul((complement as f64), (x as f64)), (y as f64)), env.x87_mul((sine as f64), (z as f64))) as f32);
    env.set_fix::<f32>(this_ + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_sub(env.x87_mul(env.x87_mul((complement as f64), (x as f64)), (z as f64)), env.x87_mul((sine as f64), (y as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (x as f64)), (y as f64)), env.x87_mul((sine as f64), (z as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_add(env.x87_mul(env.x87_mul((complement as f64), (x as f64)), (x as f64)), (cosine as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t9);
    __pc = 8;
    }
    10 => {
    x = env.fix::<f32>(axis + 0);
    y = env.fix::<f32>(axis + 4);
    z = env.fix::<f32>(axis + 8);
    __pc = 9;
    }
    11 => {
    complement = (env.x87_sub((1.0f32 as f64), (cosine as f64)) as f32);
    __pc = 10;
    }
    12 => {
    cosine = ((((((angle as f64) / (env.g::<f64>(39) as f64)) as f32) as f64)).cos() as f32);
    __pc = 11;
    }
    13 => {
    sine = ((((((angle as f64) / (env.g::<f64>(39) as f64)) as f32) as f64)).sin() as f32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
