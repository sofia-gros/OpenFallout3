pub fn g00963a50_m_FUN_00963a50_0(env: &mut Env, this_: u32, src: u32) -> u32 {
    let mut __pc: u32 = 15;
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
    let __t1 = env.fix::<f32>(src + 60);
    env.set_fix::<f32>(this_ + 60, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(src + 56);
    env.set_fix::<f32>(this_ + 56, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(src + 52);
    env.set_fix::<f32>(this_ + 52, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(src + 48);
    env.set_fix::<f32>(this_ + 48, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>(src + 44);
    env.set_fix::<f32>(this_ + 44, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>(src + 40);
    env.set_fix::<f32>(this_ + 40, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(src + 36);
    env.set_fix::<f32>(this_ + 36, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>(src + 32);
    env.set_fix::<f32>(this_ + 32, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<f32>(src + 28);
    env.set_fix::<f32>(this_ + 28, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.fix::<f32>(src + 24);
    env.set_fix::<f32>(this_ + 24, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.fix::<f32>(src + 20);
    env.set_fix::<f32>(this_ + 20, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = env.fix::<f32>(src + 16);
    env.set_fix::<f32>(this_ + 16, __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = env.fix::<u16>(src + 2);
    env.set_fix::<u16>(this_ + 2, __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = env.fix::<u16>(src + 0);
    env.set_fix::<u16>(this_ + 0, __t14);
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
