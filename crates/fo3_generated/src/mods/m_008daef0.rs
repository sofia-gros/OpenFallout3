pub fn g008daef0_m_Init_0(env: &mut Env, this_: u32, pPos: u32, fAngleDifference: f32, fRadius: f32) -> u32 {
    let mut src: u32 = 0;
    let mut pos: u32 = 0;
    let mut v: u32 = 0;
    let mut __pc: u32 = 26;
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
    let __t1 = (((((env.fix::<f32>(this_ + 96) as f64) / (((fAngleDifference as f64)).sin() as f64)) as f64) * (env.fix::<f32>(this_ + 32) as f64)) as f32);
    env.set_fix::<f32>(this_ + 100, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 1.175494351e-38f32;
    env.set_fix::<f32>(this_ + 80, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 1.175494351e-38f32;
    env.set_fix::<f32>(this_ + 84, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (0 as u8);
    env.set_fix::<u8>(this_ + 105, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 1.175494351e-38f32;
    env.set_fix::<f32>(this_ + 88, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 108, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = 1.175494351e-38f32;
    env.set_fix::<f32>(this_ + 92, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (0 as u8);
    env.set_fix::<u8>(this_ + 104, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = 0.0f32;
    env.set_fix::<f32>((v + ((0 as u32) * 4)), __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = 0.0f32;
    env.set_fix::<f32>((v + ((1 as u32) * 4)), __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = 0.0f32;
    env.set_fix::<f32>((v + ((2 as u32) * 4)), __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = 0.0f32;
    env.set_fix::<f32>((v + ((3 as u32) * 4)), __t12);
    __pc = 12;
    }
    14 => {
    v = ((this_ + 48) as u32);
    __pc = 13;
    }
    15 => {
    let __t13 = 32;
    env.set_fix::<i32>(this_ + 36, __t13);
    __pc = 14;
    }
    16 => {
    let __t14 = fRadius;
    env.set_fix::<f32>(this_ + 96, __t14);
    __pc = 15;
    }
    17 => {
    let __t15 = 0;
    env.set_fix::<i32>(this_ + 40, __t15);
    __pc = 16;
    }
    18 => {
    let __t16 = 0;
    env.set_fix::<i32>(this_ + 4, __t16);
    __pc = 17;
    }
    19 => {
    let __t17 = (((fAngleDifference as f64)).cos() as f32);
    env.set_fix::<f32>(this_ + 32, __t17);
    __pc = 18;
    }
    20 => {
    let __t18 = env.fix::<f32>(src + ((3 as u32) * 4));
    env.set_fix::<f32>((pos + ((3 as u32) * 4)), __t18);
    __pc = 19;
    }
    21 => {
    let __t19 = env.fix::<f32>(src + ((2 as u32) * 4));
    env.set_fix::<f32>((pos + ((2 as u32) * 4)), __t19);
    __pc = 20;
    }
    22 => {
    let __t20 = env.fix::<f32>(src + ((1 as u32) * 4));
    env.set_fix::<f32>((pos + ((1 as u32) * 4)), __t20);
    __pc = 21;
    }
    23 => {
    let __t21 = env.fix::<f32>(src + ((0 as u32) * 4));
    env.set_fix::<f32>((pos + ((0 as u32) * 4)), __t21);
    __pc = 22;
    }
    24 => {
    pos = ((this_ + 16) as u32);
    __pc = 23;
    }
    25 => {
    src = (pPos as u32);
    __pc = 24;
    }
    26 => {
    let __t22 = env.obj_base(12, 4);
    env.set_fix::<u32>(this_ + 0, __t22);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
