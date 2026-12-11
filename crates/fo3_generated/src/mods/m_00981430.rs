pub fn g00981430_m_FUN_00981430_0(env: &mut Env, this_: u32, src: u32, pair: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(pair + 12);
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(pair + 8);
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(src + 92) as f64), (env.fix::<f32>(src + 272) as f64)) as f32);
    env.set_fix::<f32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(src + 8);
    env.set_fix::<f32>(this_ + 32, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>(src + 84) as f64), (env.fix::<f32>(src + 272) as f64)) as f32);
    env.set_fix::<f32>(this_ + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(src + 8);
    env.set_fix::<f32>(this_ + 68, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(src + 4);
    env.set_fix::<f32>(this_ + 64, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_mul((env.fix::<f32>(src + 288) as f64), (env.fix::<f32>(src + 284) as f64)) as f32);
    env.set_fix::<f32>(this_ + 24, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(src + 288);
    env.set_fix::<f32>(this_ + 20, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>(src + 272);
    env.set_fix::<f32>(this_ + 8, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.x87_mul((env.fix::<f32>(src + 284) as f64), (env.fix::<f32>(src + 268) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>(src + 268);
    env.set_fix::<f32>(this_ + 0, __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
