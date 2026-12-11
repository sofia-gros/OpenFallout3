pub fn g0086c220_m_FUN_0086c220_0(env: &mut Env, this_: u32, mult: f32, now: bool) -> () {
    let mut global: bool = false;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(40);
    env.set_g::<f32>(39, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if now { 1 } else { 0 };
    }
    3 => {
    let __t2 = mult;
    env.set_g::<f32>(40, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (env.g::<f32>(39) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t3);
    __pc = 0;
    }
    5 => {
    let __t4 = mult;
    env.set_g::<f32>(39, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_div((env.fix::<f32>(this_ + 12) as f64), (env.g::<f32>(39) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t5);
    __pc = 5;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if ((mult as f64) == (env.g::<f32>(39) as f64)) { 7 } else { 6 };
    }
    9 => {
    let __t6 = mult;
    env.set_g::<f32>(40, __t6);
    __pc = 8;
    }
    10 => {
    __pc = if global { 3 } else { 9 };
    }
    11 => {
    global = env.fix::<bool>(this_ + 24);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
