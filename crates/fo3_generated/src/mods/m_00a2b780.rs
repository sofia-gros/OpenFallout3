pub fn g00a2b780_m_FUN_00a2b780_0(env: &mut Env, this_: u32, src: u32) -> u32 {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>(src + 32);
    env.set_fix::<i32>(this_ + 32, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(src + 28);
    env.set_fix::<f32>(this_ + 28, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(src + 24);
    env.set_fix::<f32>(this_ + 24, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(src + 20);
    env.set_fix::<f32>(this_ + 20, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>(src + 16);
    env.set_fix::<f32>(this_ + 16, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>(src + 12);
    env.set_fix::<f32>(this_ + 12, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(src + 8);
    env.set_fix::<f32>(this_ + 8, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>(src + 4);
    env.set_fix::<f32>(this_ + 4, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<f32>(src + 0);
    env.set_fix::<f32>(this_ + 0, __t9);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
