pub fn g0097e570_m_Q3Bool_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((b) as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g0097e570_fn_4(env: &mut Env, a: u32, b: u32) -> f32 {
    let d: u32 = env.alloc(16);
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(d + 0) as f64), (env.fix::<f32>(d + 0) as f64)), env.x87_mul((env.fix::<f32>(d + 4) as f64), (env.fix::<f32>(d + 4) as f64))), env.x87_mul((env.fix::<f32>(d + 8) as f64), (env.fix::<f32>(d + 8) as f64))), env.x87_mul((env.fix::<f32>(d + 12) as f64), (env.fix::<f32>(d + 12) as f64))) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(a + 12) as f64), (env.fix::<f32>(b + 12) as f64)) as f32);
    env.set_fix::<f32>(d + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t4);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0097e570_m_FUN_0097e570_0(env: &mut Env, this_: u32, o: u32) -> u32 {
    let mut f: f32 = 0.0;
    let mut orot: u32 = 0;
    let d: u32 = env.alloc(16);
    let mut lenSq: f32 = 0.0;
    let mut tol: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g0097e570_m_Q3Bool_1(env, __ctor_tmp_2, false); __ctor_tmp_2 };
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(orot + 12);
    env.set_fix::<f32>((this_ + 64) + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(orot + 8);
    env.set_fix::<f32>((this_ + 64) + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(orot + 4);
    env.set_fix::<f32>((this_ + 64) + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(orot + 0);
    env.set_fix::<f32>((this_ + 64) + 0, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>((o + 304) + 12);
    env.set_fix::<f32>((this_ + 48) + 12, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.fix::<f32>((o + 304) + 8);
    env.set_fix::<f32>((this_ + 48) + 8, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>((o + 304) + 4);
    env.set_fix::<f32>((this_ + 48) + 4, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = env.fix::<f32>((o + 304) + 0);
    env.set_fix::<f32>((this_ + 48) + 0, __t8);
    __pc = 8;
    }
    10 => {
    return { let __ctor_tmp_3: u32 = env.alloc(1); g0097e570_m_Q3Bool_1(env, __ctor_tmp_3, true); __ctor_tmp_3 };
    __pc = 9;
    }
    11 => {
    __pc = if ((a as f64) < (b as f64)) { 10 } else { 9 };
    }
    12 => {
    b = (env.x87_mul((env.fix::<f32>(this_ + 96) as f64), (env.fix::<f32>(this_ + 96) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    a = (env.x87_mul(env.x87_mul((r as f64), (f as f64)), (f as f64)) as f32);
    __pc = 12;
    }
    14 => {
    r = g0097e570_fn_4(env, (this_ + 64), orot);
    __pc = 13;
    }
    15 => {
    __pc = if ((lenSq as f64) < (tol as f64)) { 14 } else { 9 };
    }
    16 => {
    tol = (env.x87_mul((env.fix::<f32>(this_ + 92) as f64), (env.fix::<f32>(this_ + 92) as f64)) as f32);
    __pc = 15;
    }
    17 => {
    lenSq = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(d + 0) as f64), (env.fix::<f32>(d + 0) as f64)), env.x87_mul((env.fix::<f32>(d + 4) as f64), (env.fix::<f32>(d + 4) as f64))), env.x87_mul((env.fix::<f32>(d + 8) as f64), (env.fix::<f32>(d + 8) as f64))) as f32);
    __pc = 16;
    }
    18 => {
    let __t9 = (env.x87_sub((env.fix::<f32>((this_ + 48) + 8) as f64), (env.fix::<f32>((o + 304) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t9);
    __pc = 17;
    }
    19 => {
    let __t10 = (env.x87_sub((env.fix::<f32>((this_ + 48) + 4) as f64), (env.fix::<f32>((o + 304) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t10);
    __pc = 18;
    }
    20 => {
    let __t11 = (env.x87_sub((env.fix::<f32>((this_ + 48) + 0) as f64), (env.fix::<f32>((o + 304) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t11);
    __pc = 19;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    orot = (o + 336);
    __pc = 21;
    }
    23 => {
    f = env.fix::<f32>(o + 384);
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
