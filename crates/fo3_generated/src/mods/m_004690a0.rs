pub fn g004690a0_m_FUN_004690a0_0(env: &mut Env, this_: u32, src: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(src + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(src + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(src + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 20, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(src + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.g::<f32>(3);
    env.set_fix::<f32>(this_ + 156, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.g::<f32>(2);
    env.set_fix::<f32>(this_ + 152, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.g::<f32>(1);
    env.set_fix::<f32>(this_ + 148, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.g::<f32>(0);
    env.set_fix::<f32>(this_ + 144, __t8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
