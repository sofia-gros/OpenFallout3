pub fn g00cacf10_m_dot3_2(env: &mut Env, this_: u32, o: u32) -> f32 {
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

pub fn g00cacf10_m_add4_4(env: &mut Env, this_: u32, a: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(a + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(a + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(a + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(a + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00cacf10_m_setCross_5(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut nx: f32 = 0.0;
    let mut ny: f32 = 0.0;
    let mut nz: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = nz;
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ny;
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = nx;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    nz = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 4) as f64)), env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 0) as f64))) as f32);
    __pc = 4;
    }
    6 => {
    ny = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 0) as f64)), env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    nx = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 8) as f64)), env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 4) as f64))) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00cacf10_m_FUN_00917120_3(env: &mut Env, this_: u32, in_: u32, out: u32) -> () {
    let d: u32 = env.alloc(16);
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>((this_ + 304) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>((this_ + 304) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(in_ + 0) as f64), (env.fix::<f32>((this_ + 304) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t3);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00cacf10_m_getChild_6(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add((this_ as u32), (env.fix::<i8>(this_ + 16) as i64)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00cacf10_m_FUN_00921660_1(env: &mut Env, this_: u32, a: u32, b: u32) -> f32 {
    let mut sa: u32 = 0;
    let mut dot: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut c: f32 = 0.0;
    let mut dw: f32 = 0.0;
    let posA: u32 = env.alloc(16);
    let mut rigidBodyA: u32 = 0;
    let posB: u32 = env.alloc(16);
    let mut sb: u32 = 0;
    let mut rigidBodyB: u32 = 0;
    let d: u32 = env.alloc(16);
    let mut dist: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 26;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    r = (((((((dist as f64) * (env.g::<f64>(96) as f64)) as f64) + (((c as f64) * (env.g::<f64>(97) as f64)) as f64)) as f64) + (dw as f64)) as f32);
    __pc = 1;
    }
    3 => {
    dist = g00cacf10_m_dot3_2(env, d, d);
    __pc = 2;
    }
    4 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(posA + 8) as f64), (env.fix::<f32>(posB + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(posA + 4) as f64), (env.fix::<f32>(posB + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(posA + 0) as f64), (env.fix::<f32>(posB + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t3);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if (rigidBodyB != PTR_NULL) { 8 } else { 7 };
    }
    10 => {
    rigidBodyB = g00cacf10_m_getChild_6(env, sb);
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<i8>(sb + 24) as i32) == (1 as i32)) { 10 } else { 7 };
    }
    12 => {
    sb = env.fix::<u32>(b + 40);
    __pc = 11;
    }
    13 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(posB + 12, __t4);
    let __t5 = __t4;
    env.set_fix::<f32>(posB + 8, __t5);
    let __t6 = __t5;
    env.set_fix::<f32>(posB + 4, __t6);
    let __t7 = __t6;
    env.set_fix::<f32>(posB + 0, __t7);
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = if (rigidBodyA != PTR_NULL) { 15 } else { 14 };
    }
    17 => {
    rigidBodyA = g00cacf10_m_getChild_6(env, sa);
    __pc = 16;
    }
    18 => {
    __pc = if ((env.fix::<i8>(sa + 24) as i32) == (1 as i32)) { 17 } else { 14 };
    }
    19 => {
    let __t8 = 0.0f32;
    env.set_fix::<f32>(posA + 12, __t8);
    let __t9 = __t8;
    env.set_fix::<f32>(posA + 8, __t9);
    let __t10 = __t9;
    env.set_fix::<f32>(posA + 4, __t10);
    let __t11 = __t10;
    env.set_fix::<f32>(posA + 0, __t11);
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    21 => {
    let __t12 = (env.x87_mul((dw as f64), (dw as f64)) as f32);
    dw = __t12;
    __pc = 20;
    }
    22 => {
    dw = (env.x87_sub((env.fix::<f32>((a + 16) + 12) as f64), (env.fix::<f32>((b + 16) + 12) as f64)) as f32);
    __pc = 21;
    }
    23 => {
    c = (env.x87_mul(env.x87_mul((env.fix::<f32>(this_ + 96) as f64), (env.fix::<f32>(this_ + 96) as f64)), (t as f64)) as f32);
    __pc = 22;
    }
    24 => {
    t = (env.x87_sub((1.0f32 as f64), (dot as f64)) as f32);
    __pc = 23;
    }
    25 => {
    dot = g00cacf10_m_dot3_2(env, (a + 16), (b + 16));
    __pc = 24;
    }
    26 => {
    sa = env.fix::<u32>(a + 40);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00cacf10_m_FUN_00cacf10_0(env: &mut Env, this_: u32, arg: u32) -> i32 {
    let s: u32 = env.alloc(8);
    let mut i: i32 = 0;
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(s + 4);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = if ((((i) + 1) as i32) < (env.fix::<i32>(this_ + 120) as i32)) { 6 } else { 1 };
    }
    3 => {
    let __t1 = i;
    env.set_fix::<i32>(s + 4, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = d;
    env.set_fix::<f32>(s + 0, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if ((d as f64) < (env.fix::<f32>(s + 0) as f64)) { 4 } else { 2 };
    }
    6 => {
    d = g00cacf10_m_FUN_00921660_1(env, (this_ as u32), (arg as u32), ((((env.fix::<i32>(this_ + 116) as i32) + (((i as i32) * (64 as i32)) as i32)) as u32) as u32));
    __pc = 5;
    }
    7 => {
    return (-1);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<i32>(this_ + 120) as i32) <= (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    i = 0;
    __pc = 8;
    }
    10 => {
    let __t3 = (-1);
    env.set_fix::<i32>(s + 4, __t3);
    __pc = 9;
    }
    11 => {
    let __t4 = env.g::<f32>(3);
    env.set_fix::<f32>(s + 0, __t4);
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}
