pub fn g00a091b0_m_FUN_00a091b0_0(env: &mut Env, this_: u32, source: u32) -> u32 {
    let mut a40: u32 = 0;
    let mut a44: u32 = 0;
    let mut tail: u32 = 0;
    let mut __pc: u32 = 23;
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
    let __t1 = env.fix::<u32>(tail + 72);
    env.set_fix::<u32>(this_ + 72, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(tail + 60);
    env.set_fix::<f32>(this_ + 60, __t2);
    __pc = 2;
    }
    4 => {
    tail = source;
    __pc = 3;
    }
    5 => {
    let __t3 = env.fix::<f32>(source + 56);
    env.set_fix::<f32>(this_ + 56, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = env.fix::<f32>(source + 52);
    env.set_fix::<f32>(this_ + 52, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<f32>(source + 48);
    env.set_fix::<f32>(this_ + 48, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = env.fix::<f32>(source + 44);
    env.set_fix::<f32>(this_ + 44, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = env.fix::<f32>(source + 40);
    env.set_fix::<f32>(this_ + 40, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = env.fix::<f32>(source + 36);
    env.set_fix::<f32>(this_ + 36, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = env.fix::<f32>(source + 32);
    env.set_fix::<f32>(this_ + 32, __t9);
    __pc = 10;
    }
    12 => {
    let __t10 = env.fix::<f32>(source + 28);
    env.set_fix::<f32>(this_ + 28, __t10);
    __pc = 11;
    }
    13 => {
    let __t11 = env.fix::<f32>(source + 24);
    env.set_fix::<f32>(this_ + 24, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = a44;
    env.set_fix::<u32>(this_ + 68, __t12);
    __pc = 13;
    }
    15 => {
    let __t13 = env.fix::<f32>(source + 20);
    env.set_fix::<f32>(this_ + 20, __t13);
    __pc = 14;
    }
    16 => {
    a44 = env.fix::<u32>(source + 68);
    __pc = 15;
    }
    17 => {
    let __t14 = a40;
    env.set_fix::<u32>(this_ + 64, __t14);
    __pc = 16;
    }
    18 => {
    let __t15 = env.fix::<f32>(source + 16);
    env.set_fix::<f32>(this_ + 16, __t15);
    __pc = 17;
    }
    19 => {
    a40 = env.fix::<u32>(source + 64);
    __pc = 18;
    }
    20 => {
    let __t16 = env.fix::<u16>(source + 6);
    env.set_fix::<u16>(this_ + 6, __t16);
    __pc = 19;
    }
    21 => {
    let __t17 = env.fix::<u16>(source + 4);
    env.set_fix::<u16>(this_ + 4, __t17);
    __pc = 20;
    }
    22 => {
    let __t18 = env.fix::<u8>(source + 2);
    env.set_fix::<u8>(this_ + 2, __t18);
    __pc = 21;
    }
    23 => {
    let __t19 = env.fix::<u16>(source + 0);
    env.set_fix::<u16>(this_ + 0, __t19);
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
