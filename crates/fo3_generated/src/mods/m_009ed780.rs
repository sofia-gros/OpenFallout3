pub fn g009ed780_m_FUN_009ed780_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut __pc: u32 = 8;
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
    let __t2 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 32) + 8) as f64), (x as f64)), env.x87_mul((env.fix::<f32>((this_ + 48) + 8) as f64), (y as f64))), env.x87_mul((env.fix::<f32>((this_ + 64) + 8) as f64), (z as f64))), (env.fix::<f32>((this_ + 80) + 8) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 32) + 4) as f64), (x as f64)), env.x87_mul((env.fix::<f32>((this_ + 48) + 4) as f64), (y as f64))), env.x87_mul((env.fix::<f32>((this_ + 64) + 4) as f64), (z as f64))), (env.fix::<f32>((this_ + 80) + 4) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 32) + 0) as f64), (x as f64)), env.x87_mul((env.fix::<f32>((this_ + 48) + 0) as f64), (y as f64))), env.x87_mul((env.fix::<f32>((this_ + 64) + 0) as f64), (z as f64))), (env.fix::<f32>((this_ + 80) + 0) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t4);
    __pc = 3;
    }
    5 => {
    z = env.fix::<f32>(out + 8);
    __pc = 4;
    }
    6 => {
    y = env.fix::<f32>(out + 4);
    __pc = 5;
    }
    7 => {
    x = env.fix::<f32>(out + 0);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed780_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
