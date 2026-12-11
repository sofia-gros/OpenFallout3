pub fn g00432c00_m_FUN_00432c00_0(env: &mut Env, this_: u32) -> f32 {
    let mut dot: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut len: f32 = 0.0;
    let mut inv: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return len;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 3;
    }
    5 => {
    inv = (env.x87_div((1.0f32 as f64), (len as f64)) as f32);
    __pc = 4;
    }
    6 => {
    return r;
    __pc = 0;
    }
    7 => {
    r = 0.0f32;
    __pc = 6;
    }
    8 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 8, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(this_ + 0, __t6);
    __pc = 9;
    }
    11 => {
    __pc = if ((len as f64) > (1e-6f32 as f64)) { 5 } else { 10 };
    }
    12 => {
    len = t;
    __pc = 11;
    }
    13 => {
    t = (((dot as f64)).sqrt() as f32);
    __pc = 12;
    }
    14 => {
    dot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
