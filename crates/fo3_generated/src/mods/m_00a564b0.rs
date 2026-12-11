pub fn g00a564b0_m_hkBool_1(env: &mut Env, this_: u32, b: bool) -> () {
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

pub fn g00a564b0_m_LengthSquared3_4(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00a564b0_m_Dot3_5(env: &mut Env, this_: u32, o: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(o + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(o + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(o + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00a564b0_m_SetSub3_6(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a564b0_m_SetCross_8(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 4) as f64)), env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 0) as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 0) as f64)), env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 8) as f64)), env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 4) as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a564b0_fn_0(env: &mut Env, a: u32, b: u32, c: u32, tolerance: f32) -> u32 {
    let e1: u32 = env.alloc(16);
    let e2: u32 = env.alloc(16);
    let n: u32 = env.alloc(16);
    let f1: u32 = env.alloc(16);
    let f2: u32 = env.alloc(16);
    let m: u32 = env.alloc(16);
    let g1: u32 = env.alloc(16);
    let g2: u32 = env.alloc(16);
    let mut d: f32 = 0.0;
    let mut l1: f32 = 0.0;
    let mut l2: f32 = 0.0;
    let mut prod: f32 = 0.0;
    let mut dd: f32 = 0.0;
    let mut diff: f32 = 0.0;
    let mut __pc: u32 = 29;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00a564b0_m_hkBool_1(env, __ctor_tmp_2, false); __ctor_tmp_2 };
    __pc = 0;
    }
    2 => {
    return { let __ctor_tmp_3: u32 = env.alloc(1); g00a564b0_m_hkBool_1(env, __ctor_tmp_3, true); __ctor_tmp_3 };
    __pc = 1;
    }
    3 => {
    __pc = if ((diff as f64) == (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    diff = (env.x87_sub((prod as f64), (dd as f64)) as f32);
    __pc = 3;
    }
    5 => {
    dd = (env.x87_mul((d as f64), (d as f64)) as f32);
    __pc = 4;
    }
    6 => {
    prod = (env.x87_mul((l1 as f64), (l2 as f64)) as f32);
    __pc = 5;
    }
    7 => {
    l2 = g00a564b0_m_LengthSquared3_4(env, g2);
    __pc = 6;
    }
    8 => {
    l1 = g00a564b0_m_LengthSquared3_4(env, g1);
    __pc = 7;
    }
    9 => {
    d = g00a564b0_m_Dot3_5(env, g2, g1);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    return { let __ctor_tmp_7: u32 = env.alloc(1); g00a564b0_m_hkBool_1(env, __ctor_tmp_7, true); __ctor_tmp_7 };
    __pc = 13;
    }
    15 => {
    __pc = if (((g00a564b0_m_LengthSquared3_4(env, n) as f64) < (tolerance as f64)) || ((g00a564b0_m_LengthSquared3_4(env, m) as f64) < (tolerance as f64))) { 14 } else { 13 };
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    let __t1 = (env.x87_sub(env.x87_mul((env.fix::<f32>(e1 + 0) as f64), (env.fix::<f32>(e2 + 4) as f64)), env.x87_mul((env.fix::<f32>(e1 + 4) as f64), (env.fix::<f32>(e2 + 0) as f64))) as f32);
    env.set_fix::<f32>(n + 8, __t1);
    __pc = 21;
    }
    23 => {
    let __t2 = (env.x87_sub(env.x87_mul((env.fix::<f32>(e1 + 8) as f64), (env.fix::<f32>(e2 + 0) as f64)), env.x87_mul((env.fix::<f32>(e1 + 0) as f64), (env.fix::<f32>(e2 + 8) as f64))) as f32);
    env.set_fix::<f32>(n + 4, __t2);
    __pc = 22;
    }
    24 => {
    let __t3 = (env.x87_sub(env.x87_mul((env.fix::<f32>(e1 + 4) as f64), (env.fix::<f32>(e2 + 8) as f64)), env.x87_mul((env.fix::<f32>(e1 + 8) as f64), (env.fix::<f32>(e2 + 4) as f64))) as f32);
    env.set_fix::<f32>(n + 0, __t3);
    __pc = 23;
    }
    25 => {
    __pc = 24;
    }
    26 => {
    __pc = 25;
    }
    27 => {
    __pc = 26;
    }
    28 => {
    __pc = 27;
    }
    29 => {
    __pc = 28;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
