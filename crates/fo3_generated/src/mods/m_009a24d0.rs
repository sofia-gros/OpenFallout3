pub fn g009a24d0_fn_0(env: &mut Env, a: u32, b: u32, c: u32, out: u32) -> () {
    let n: u32 = env.alloc(16);
    let res: u32 = env.alloc(16);
    let mut len2: f32 = 0.0;
    let mut dp: f32 = 0.0;
    let mut num: f32 = 0.0;
    let mut ny: f32 = 0.0;
    let mut nx: f32 = 0.0;
    let mut px: f64 = 0.0;
    let mut __pc: u32 = 33;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_mul((env.fix::<f32>(n + 12) as f64), (num as f64)), (env.fix::<f32>(b + ((3 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_mul((env.fix::<f32>(n + 8) as f64), (num as f64)), (env.fix::<f32>(b + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_mul((num as f64), (ny as f64)), (env.fix::<f32>(b + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_mul((num as f64), (nx as f64)), (env.fix::<f32>(b + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_div((num as f64), (len2 as f64)) as f32);
    num = __t5;
    __pc = 4;
    }
    6 => {
    return;
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>(c + ((3 as u32) * 4));
    env.set_fix::<f32>((out + ((3 as u32) * 4)), __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(c + ((2 as u32) * 4));
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>(c + ((1 as u32) * 4));
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<f32>(c + ((0 as u32) * 4));
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t9);
    __pc = 9;
    }
    11 => {
    __pc = if ((len2 as f64) <= (num as f64)) { 10 } else { 5 };
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    let __t10 = env.fix::<f32>(b + ((3 as u32) * 4));
    env.set_fix::<f32>((out + ((3 as u32) * 4)), __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = env.fix::<f32>(b + ((2 as u32) * 4));
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t11);
    __pc = 13;
    }
    15 => {
    let __t12 = env.fix::<f32>(b + ((1 as u32) * 4));
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t12);
    __pc = 14;
    }
    16 => {
    let __t13 = env.fix::<f32>(b + ((0 as u32) * 4));
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t13);
    __pc = 15;
    }
    17 => {
    __pc = if ((num as f64) <= (0.0f32 as f64)) { 16 } else { 11 };
    }
    18 => {
    let __t14 = ((-(dp as f64)) as f32);
    num = __t14;
    __pc = 17;
    }
    19 => {
    let __t15 = (((((px as f64) + (env.x87_mul((ny as f64), (env.fix::<f32>(res + 4) as f64)) as f64)) as f64) + (env.x87_mul((env.fix::<f32>(n + 8) as f64), (env.fix::<f32>(res + 8) as f64)) as f64)) as f32);
    dp = __t15;
    __pc = 18;
    }
    20 => {
    px = env.x87_mul((nx as f64), (env.fix::<f32>(res + 0) as f64));
    __pc = 19;
    }
    21 => {
    let __t16 = (env.x87_add(env.x87_add(env.x87_mul((nx as f64), (nx as f64)), env.x87_mul((ny as f64), (ny as f64))), env.x87_mul((env.fix::<f32>(n + 8) as f64), (env.fix::<f32>(n + 8) as f64))) as f32);
    len2 = __t16;
    __pc = 20;
    }
    22 => {
    nx = env.fix::<f32>(n + 0);
    __pc = 21;
    }
    23 => {
    ny = env.fix::<f32>(n + 4);
    __pc = 22;
    }
    24 => {
    let __t17 = (env.x87_sub((env.fix::<f32>(c + ((3 as u32) * 4)) as f64), (env.fix::<f32>(b + ((3 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(n + 12, __t17);
    __pc = 23;
    }
    25 => {
    let __t18 = (env.x87_sub((env.fix::<f32>(c + ((2 as u32) * 4)) as f64), (env.fix::<f32>(b + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(n + 8, __t18);
    __pc = 24;
    }
    26 => {
    let __t19 = (env.x87_sub((env.fix::<f32>(c + ((1 as u32) * 4)) as f64), (env.fix::<f32>(b + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(n + 4, __t19);
    __pc = 25;
    }
    27 => {
    let __t20 = (env.x87_sub((env.fix::<f32>(c + ((0 as u32) * 4)) as f64), (env.fix::<f32>(b + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(n + 0, __t20);
    __pc = 26;
    }
    28 => {
    let __t21 = (env.x87_sub((env.fix::<f32>(b + ((2 as u32) * 4)) as f64), (env.fix::<f32>(a + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(res + 8, __t21);
    __pc = 27;
    }
    29 => {
    let __t22 = (env.x87_sub((env.fix::<f32>(b + ((1 as u32) * 4)) as f64), (env.fix::<f32>(a + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(res + 4, __t22);
    __pc = 28;
    }
    30 => {
    let __t23 = (env.x87_sub((env.fix::<f32>(b + ((0 as u32) * 4)) as f64), (env.fix::<f32>(a + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(res + 0, __t23);
    __pc = 29;
    }
    31 => {
    __pc = 30;
    }
    32 => {
    __pc = 31;
    }
    33 => {
    __pc = 32;
    }
    _ => { break; }
    }
    }
}
