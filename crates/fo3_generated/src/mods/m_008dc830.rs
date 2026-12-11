pub fn g008dc830_m_FUN_008dc830_0(env: &mut Env, this_: u32) -> () {
    let mut target: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64((((env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 60) as f32) as f64) * (0.25f64 as f64))) as u32);
    env.set_fix::<u32>(this_ + 664, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_to_i64((((env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 56) as f32) as f64) * (0.25f64 as f64))) as u32);
    env.set_fix::<u32>(this_ + 668, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 4);
    env.set_fix::<f32>(this_ + 656, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 24);
    env.set_fix::<f32>(target + 28, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 12);
    env.set_fix::<f32>(target + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) + 16);
    env.set_fix::<f32>(target + 12, __t6);
    __pc = 5;
    }
    7 => {
    target = env.fix::<u32>(env.fix::<u32>(this_ + 76));
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(this_ + 676) + 24) != PTR_NULL) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}
