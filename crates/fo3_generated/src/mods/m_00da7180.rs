pub fn g00da7180_m_FUN_00da7180_0(env: &mut Env, this_: u32, src: u32) -> u32 {
    let mut __pc: u32 = 8;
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
    let __t1 = env.fix::<u32>(src + 48);
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>(src + 44);
    env.set_fix::<u32>(this_ + 44, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(src + 40);
    env.set_fix::<f32>(this_ + 40, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<u32>(src + 36);
    env.set_fix::<u32>(this_ + 36, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>(src + 32);
    env.set_fix::<f32>(this_ + 32, __t5);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
