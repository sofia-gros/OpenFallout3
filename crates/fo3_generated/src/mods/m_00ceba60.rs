pub fn g00ceba60_m_Scalar469_1(env: &mut Env, this_: u32, v: f32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<f32>(this_ + 12, v);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00ceba60_fn_0(env: &mut Env, a: f32, b: f32, target: u32) -> i32 {
    let mut out: u32 = 0;
    let x: u32 = env.alloc(16);
    let mut __pc: u32 = 31;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    let __t1 = b;
    env.set_fix::<f32>(out + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((a as f64) * (((((a as f64) * (env.g::<f64>(24) as f64)) as f64) * (a as f64)) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(out + 16, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(out + 20, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>(out + 24, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(out + 28, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(x + 12);
    env.set_fix::<f32>(out + 72, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>(x + 12);
    env.set_fix::<f32>(out + 52, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.fix::<f32>(x + 12);
    env.set_fix::<f32>(out + 32, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = 1.0f32;
    env.set_fix::<f32>(out + 72, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = 1.0f32;
    env.set_fix::<f32>(out + 52, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = 1.0f32;
    env.set_fix::<f32>(out + 32, __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = 0.0f32;
    env.set_fix::<f32>(out + 76, __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = 0.0f32;
    env.set_fix::<f32>(out + 72, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = 0.0f32;
    env.set_fix::<f32>(out + 68, __t15);
    __pc = 15;
    }
    17 => {
    let __t16 = 0.0f32;
    env.set_fix::<f32>(out + 64, __t16);
    __pc = 16;
    }
    18 => {
    let __t17 = 0.0f32;
    env.set_fix::<f32>(out + 60, __t17);
    __pc = 17;
    }
    19 => {
    let __t18 = 0.0f32;
    env.set_fix::<f32>(out + 56, __t18);
    __pc = 18;
    }
    20 => {
    let __t19 = 0.0f32;
    env.set_fix::<f32>(out + 52, __t19);
    __pc = 19;
    }
    21 => {
    let __t20 = 0.0f32;
    env.set_fix::<f32>(out + 48, __t20);
    __pc = 20;
    }
    22 => {
    let __t21 = 0.0f32;
    env.set_fix::<f32>(out + 44, __t21);
    __pc = 21;
    }
    23 => {
    let __t22 = 0.0f32;
    env.set_fix::<f32>(out + 40, __t22);
    __pc = 22;
    }
    24 => {
    let __t23 = 0.0f32;
    env.set_fix::<f32>(out + 36, __t23);
    __pc = 23;
    }
    25 => {
    let __t24 = 0.0f32;
    env.set_fix::<f32>(out + 32, __t24);
    __pc = 24;
    }
    26 => {
    g00ceba60_m_Scalar469_1(env, x, (((env.x87_mul(env.x87_mul((a as f64), (b as f64)), (a as f64)) as f64) * (env.g::<f64>(23) as f64)) as f32));
    __pc = 25;
    }
    27 => {
    out = (target as u32);
    __pc = 26;
    }
    28 => {
    return 1;
    __pc = 27;
    }
    29 => {
    __pc = if ((a as f64) <= (0.0f32 as f64)) { 28 } else { 27 };
    }
    30 => {
    return 1;
    __pc = 29;
    }
    31 => {
    __pc = if ((b as f64) <= (0.0f32 as f64)) { 30 } else { 29 };
    }
    _ => { break; }
    }
    }
    return 0;
}
