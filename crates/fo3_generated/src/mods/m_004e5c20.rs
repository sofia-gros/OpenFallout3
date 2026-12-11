pub fn g004e5c20_m_FUN_004e5c20_0(env: &mut Env, this_: u32) -> () {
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
