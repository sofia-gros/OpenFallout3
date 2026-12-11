pub fn g004e60f0_m_FUN_004e5c20_2(env: &mut Env, this_: u32) -> () {
    let mut self_: u32 = 0;
    let mut len: f32 = 0.0;
    let mut inv: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(self_ + 12) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(self_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(self_ + 8) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(self_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(self_ + 4) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(self_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(self_ + 0) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(self_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    inv = (if ((len as f64) != (0.0f64 as f64)) { (((1.0f64 as f64) / (((len as f64)).sqrt() as f64)) as f32) } else { 0.0f32 });
    __pc = 4;
    }
    6 => {
    len = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(self_ + 4) as f64), (env.fix::<f32>(self_ + 4) as f64)), env.x87_mul((env.fix::<f32>(self_ + 0) as f64), (env.fix::<f32>(self_ + 0) as f64))), env.x87_mul((env.fix::<f32>(self_ + 8) as f64), (env.fix::<f32>(self_ + 8) as f64))), env.x87_mul((env.fix::<f32>(self_ + 12) as f64), (env.fix::<f32>(self_ + 12) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    self_ = this_;
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g004e60f0_m_Vector1188_3(env: &mut Env, this_: u32, input: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<f32>(this_ + 0, env.fix::<f32>(input + 4));
    env.set_fix::<f32>(this_ + 4, env.fix::<f32>(input + 8));
    env.set_fix::<f32>(this_ + 8, env.fix::<f32>(input + 12));
    env.set_fix::<f32>(this_ + 12, env.fix::<f32>(input + 0));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g004e60f0_m_FUN_004e60f0_0(env: &mut Env, this_: u32, input: u32) -> () {
    let value: u32 = env.alloc(16);
    let mut __pc: u32 = 3;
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
    3 => {
    g004e60f0_m_Vector1188_3(env, value, input);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g004e60f0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
