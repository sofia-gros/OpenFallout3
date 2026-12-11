pub fn g0056ad20_fn_1(env: &mut Env, dst: u32, src: u32) -> u32 {
    let kCol: u32 = env.alloc(12);
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return dst;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(kCol + 8);
    env.set_fix::<f32>(((dst + 0) + ((2 as u32) * 12)) + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(kCol + 4);
    env.set_fix::<f32>(((dst + 0) + ((1 as u32) * 12)) + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(kCol + 0);
    env.set_fix::<f32>(((dst + 0) + ((0 as u32) * 12)) + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(((src + 0) + ((2 as u32) * 16)) + 8);
    env.set_fix::<f32>(kCol + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>(((src + 0) + ((2 as u32) * 16)) + 4);
    env.set_fix::<f32>(kCol + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>(((src + 0) + ((2 as u32) * 16)) + 0);
    env.set_fix::<f32>(kCol + 0, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(kCol + 8);
    env.set_fix::<f32>(((dst + 0) + ((2 as u32) * 12)) + 4, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>(kCol + 4);
    env.set_fix::<f32>(((dst + 0) + ((1 as u32) * 12)) + 4, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<f32>(kCol + 0);
    env.set_fix::<f32>(((dst + 0) + ((0 as u32) * 12)) + 4, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.fix::<f32>(((src + 0) + ((1 as u32) * 16)) + 8);
    env.set_fix::<f32>(kCol + 8, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.fix::<f32>(((src + 0) + ((1 as u32) * 16)) + 4);
    env.set_fix::<f32>(kCol + 4, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = env.fix::<f32>(((src + 0) + ((1 as u32) * 16)) + 0);
    env.set_fix::<f32>(kCol + 0, __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = env.fix::<f32>(kCol + 8);
    env.set_fix::<f32>(((dst + 0) + ((2 as u32) * 12)) + 0, __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = env.fix::<f32>(kCol + 4);
    env.set_fix::<f32>(((dst + 0) + ((1 as u32) * 12)) + 0, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = env.fix::<f32>(kCol + 0);
    env.set_fix::<f32>(((dst + 0) + ((0 as u32) * 12)) + 0, __t15);
    __pc = 15;
    }
    17 => {
    let __t16 = env.fix::<f32>(((src + 0) + ((0 as u32) * 16)) + 8);
    env.set_fix::<f32>(kCol + 8, __t16);
    __pc = 16;
    }
    18 => {
    let __t17 = env.fix::<f32>(((src + 0) + ((0 as u32) * 16)) + 4);
    env.set_fix::<f32>(kCol + 4, __t17);
    __pc = 17;
    }
    19 => {
    let __t18 = env.fix::<f32>(((src + 0) + ((0 as u32) * 16)) + 0);
    env.set_fix::<f32>(kCol + 0, __t18);
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0056ad20_fn_0(env: &mut Env, dest: u32, source: u32) -> u32 {
    let mut scale: f64 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return dest;
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.fix::<f32>(source + 56) as f64) * (scale as f64)) as f32);
    env.set_fix::<f32>(dest + 44, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<f32>(source + 52) as f64) * (scale as f64)) as f32);
    env.set_fix::<f32>(dest + 40, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (((env.fix::<f32>(source + 48) as f64) * (scale as f64)) as f32);
    env.set_fix::<f32>(dest + 36, __t3);
    __pc = 3;
    }
    5 => {
    scale = 6.999040126800537f64;
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
