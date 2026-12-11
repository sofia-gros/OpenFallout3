pub fn g008dc750_m_FUN_008dc750_0(env: &mut Env, this_: u32) -> () {
    let mut record: u32 = 0;
    let mut out: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64(env.x87_mul(env.r24(((env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 60) as u32)) as f64), (0.25f32 as f64))) as u32);
    env.set_fix::<u32>(this_ + 664, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_to_i64(env.x87_mul(env.r24(((env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 56) as u32)) as f64), (0.25f32 as f64))) as u32);
    env.set_fix::<u32>(this_ + 668, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 24) as f64), (0.0f32 as f64)) as f32);
    env.set_fix::<f32>(out + 28, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 12) as f64), (0.1f32 as f64)) as f32);
    env.set_fix::<f32>(out + 16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 16) as f64), (0.3f32 as f64)) as f32);
    env.set_fix::<f32>(out + 12, __t5);
    __pc = 4;
    }
    6 => {
    out = env.fix::<u32>(env.fix::<u32>(this_ + 76));
    __pc = 5;
    }
    7 => {
    __pc = if (record != PTR_NULL) { 6 } else { 0 };
    }
    8 => {
    record = env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
