pub fn g009e2a20_m_Blend_2(env: &mut Env, this_: u32, a: u32, b: u32, factor: f32) -> () {
    let mut blend: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_mul((blend as f64), (env.fix::<f32>(a + 12) as f64)), env.x87_mul((factor as f64), (env.fix::<f32>(b + 12) as f64))) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_mul((blend as f64), (env.fix::<f32>(a + 8) as f64)), env.x87_mul((factor as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_mul((blend as f64), (env.fix::<f32>(a + 4) as f64)), env.x87_mul((factor as f64), (env.fix::<f32>(b + 4) as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_mul((blend as f64), (env.fix::<f32>(a + 0) as f64)), env.x87_mul((factor as f64), (env.fix::<f32>(b + 0) as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    blend = (env.x87_sub((1.0f32 as f64), (factor as f64)) as f32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g009e2a20_m_Vec4_3(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g009e2a20_m_Dot_4(env: &mut Env, this_: u32, o: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(o + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(o + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(o + 8) as f64))), (env.fix::<f32>(this_ + 12) as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g009e2a20_m_FUN_009e2a20_0(env: &mut Env, this_: u32, arg: u32, a1: u32, a2: u32) -> () {
    let mut p: u32 = 0;
    let mut r: f32 = 0.0;
    let mut A: f32 = 0.0;
    let mut s0: f32 = 0.0;
    let mut pl: u32 = 0;
    let mut B: f32 = 0.0;
    let mut s1: f32 = 0.0;
    let mut t: f32 = 0.0;
    let out: u32 = env.alloc(16);
    let mut m: i32 = 0;
    let o: u32 = env.alloc(80);
    let mut __pc: u32 = 35;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(o + 64, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>((this_ + 16) + 12);
    env.set_fix::<f32>(o + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>((this_ + 16) + 8);
    env.set_fix::<f32>(o + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>((this_ + 16) + 4);
    env.set_fix::<f32>(o + 4, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (-1);
    env.set_fix::<i32>(o + 32, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>((this_ + 16) + 0);
    env.set_fix::<f32>(o + 0, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (-1);
    env.set_fix::<i32>(o + 20, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = t;
    env.set_fix::<f32>(o + 16, __t8);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    return;
    __pc = 10;
    }
    12 => {
    __pc = if ((((m as i32) & (14 as i32)) as i32) != (14 as i32)) { 11 } else { 10 };
    }
    13 => {
    m = (((((((if ((env.fix::<f32>(out + 0) as f64) <= (env.fix::<f32>((this_ + 48) + 0) as f64)) { 8 } else { 0 }) as i32) | ((if ((env.fix::<f32>(out + 4) as f64) <= (env.fix::<f32>((this_ + 48) + 4) as f64)) { 4 } else { 0 }) as i32)) as i32) | ((if ((env.fix::<f32>(out + 8) as f64) <= (env.fix::<f32>((this_ + 48) + 8) as f64)) { 2 } else { 0 }) as i32)) as i32) | ((if ((env.fix::<f32>(out + 12) as f64) <= (env.fix::<f32>((this_ + 48) + 12) as f64)) { 1 } else { 0 }) as i32));
    __pc = 12;
    }
    14 => {
    let __t9 = (env.fix::<f32>(out + 12)).abs();
    env.set_fix::<f32>(out + 12, __t9);
    __pc = 13;
    }
    15 => {
    let __t10 = (env.fix::<f32>(out + 8)).abs();
    env.set_fix::<f32>(out + 8, __t10);
    __pc = 14;
    }
    16 => {
    let __t11 = (env.fix::<f32>(out + 4)).abs();
    env.set_fix::<f32>(out + 4, __t11);
    __pc = 15;
    }
    17 => {
    let __t12 = (env.fix::<f32>(out + 0)).abs();
    env.set_fix::<f32>(out + 0, __t12);
    __pc = 16;
    }
    18 => {
    let __t13 = (env.x87_sub((env.fix::<f32>(out + 12) as f64), (env.fix::<f32>((this_ + 32) + 12) as f64)) as f32);
    env.set_fix::<f32>(out + 12, __t13);
    __pc = 17;
    }
    19 => {
    let __t14 = (env.x87_sub((env.fix::<f32>(out + 8) as f64), (env.fix::<f32>((this_ + 32) + 8) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t14);
    __pc = 18;
    }
    20 => {
    let __t15 = (env.x87_sub((env.fix::<f32>(out + 4) as f64), (env.fix::<f32>((this_ + 32) + 4) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t15);
    __pc = 19;
    }
    21 => {
    let __t16 = (env.x87_sub((env.fix::<f32>(out + 0) as f64), (env.fix::<f32>((this_ + 32) + 0) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t16);
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    23 => {
    g009e2a20_m_Vec4_3(env, out);
    __pc = 22;
    }
    24 => {
    t = (if ((s0 as f64) <= (0.0f32 as f64)) { 0.0f32 } else { (env.x87_div((s0 as f64), env.x87_sub((s0 as f64), (s1 as f64))) as f32) });
    __pc = 23;
    }
    25 => {
    return;
    __pc = 24;
    }
    26 => {
    __pc = if (env.x87_sub((s0 as f64), (s1 as f64)) < (env.fix::<f32>(p + 52) as f64)) { 25 } else { 24 };
    }
    27 => {
    return;
    __pc = 26;
    }
    28 => {
    __pc = if ((s1 as f64) >= (0.0f32 as f64)) { 27 } else { 26 };
    }
    29 => {
    s1 = (env.x87_sub((B as f64), (r as f64)) as f32);
    __pc = 28;
    }
    30 => {
    B = g009e2a20_m_Dot_4(env, pl, (p + 16));
    __pc = 29;
    }
    31 => {
    pl = (this_ + 16);
    __pc = 30;
    }
    32 => {
    s0 = (env.x87_sub((A as f64), (r as f64)) as f32);
    __pc = 31;
    }
    33 => {
    A = g009e2a20_m_Dot_4(env, (this_ + 16), (p + 0));
    __pc = 32;
    }
    34 => {
    r = env.fix::<f32>(p + 48);
    __pc = 33;
    }
    35 => {
    p = arg;
    __pc = 34;
    }
    _ => { break; }
    }
    }
}

pub fn g009e2a20_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
