pub fn g0099fd60_fn_1(env: &mut Env, a: u32, b: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)), env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64))), env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0099fd60_m_FUN_0099fd60_0(env: &mut Env, this_: u32, v: u32, out: u32) -> () {
    let mut vx: f32 = 0.0;
    let mut vy: f32 = 0.0;
    let mut vz: f32 = 0.0;
    let d: u32 = env.alloc(16);
    let mut axis: i32 = 0;
    let mut m: f32 = 0.0;
    let mut col: u32 = 0;
    let mut t: f32 = 0.0;
    let mut bits: i32 = 0;
    let mut __pc: u32 = 30;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = bits;
    env.set_fix::<i32>(((out + 12) as u32), __t1);
    __pc = 0;
    }
    2 => {
    bits = ((axis as i32) | (1056964608 as i32));
    __pc = 1;
    }
    3 => {
    let __t2 = ((axis as i32) + (3 as i32));
    axis = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_add((env.fix::<f32>(out + 12) as f64), (env.fix::<f32>(this_ + 92) as f64)) as f32);
    env.set_fix::<f32>(out + 12, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_add((env.fix::<f32>(out + 8) as f64), (env.fix::<f32>(this_ + 88) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_add((env.fix::<f32>(out + 4) as f64), (env.fix::<f32>(this_ + 84) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_add((env.fix::<f32>(out + 0) as f64), (env.fix::<f32>(this_ + 80) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t6);
    __pc = 6;
    }
    8 => {
    __pc = if ((t as f64) > (0.0f32 as f64)) { 7 } else { 2 };
    }
    9 => {
    t = g0099fd60_fn_1(env, v, ((this_ + 80) as u32));
    __pc = 8;
    }
    10 => {
    let __t7 = env.fix::<f32>(col + 12);
    env.set_fix::<f32>(out + 12, __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = env.fix::<f32>(col + 8);
    env.set_fix::<f32>(out + 8, __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = env.fix::<f32>(col + 4);
    env.set_fix::<f32>(out + 4, __t9);
    __pc = 11;
    }
    13 => {
    let __t10 = env.fix::<f32>(col + 0);
    env.set_fix::<f32>(out + 0, __t10);
    __pc = 12;
    }
    14 => {
    col = ((this_ as u32) + ((((axis as i32) + (2 as i32)) as u32) * 16));
    __pc = 13;
    }
    15 => {
    let __t11 = 0;
    axis = __t11;
    __pc = 14;
    }
    16 => {
    __pc = if ((env.fix::<f32>(d + 0) as f64) > (m as f64)) { 15 } else { 14 };
    }
    17 => {
    let __t12 = env.fix::<f32>(d + 8);
    m = __t12;
    __pc = 16;
    }
    18 => {
    let __t13 = 2;
    axis = __t13;
    __pc = 17;
    }
    19 => {
    let __t14 = env.fix::<f32>(d + 4);
    m = __t14;
    __pc = 16;
    }
    20 => {
    let __t15 = 1;
    axis = __t15;
    __pc = 19;
    }
    21 => {
    __pc = if ((env.fix::<f32>(d + 8) as f64) > (env.fix::<f32>(d + 4) as f64)) { 18 } else { 20 };
    }
    22 => {
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    let __t16 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(((this_ + 16) + ((3 as u32) * 16)) + 0) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((3 as u32) * 16)) + 4) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((3 as u32) * 16)) + 8) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(d + 8, __t16);
    __pc = 23;
    }
    25 => {
    let __t17 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(((this_ + 16) + ((2 as u32) * 16)) + 0) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((2 as u32) * 16)) + 4) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((2 as u32) * 16)) + 8) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(d + 4, __t17);
    __pc = 24;
    }
    26 => {
    let __t18 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(((this_ + 16) + ((1 as u32) * 16)) + 0) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((1 as u32) * 16)) + 4) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>(((this_ + 16) + ((1 as u32) * 16)) + 8) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(d + 0, __t18);
    __pc = 25;
    }
    27 => {
    __pc = 26;
    }
    28 => {
    vz = env.fix::<f32>(v + 8);
    __pc = 27;
    }
    29 => {
    vy = env.fix::<f32>(v + 4);
    __pc = 28;
    }
    30 => {
    vx = env.fix::<f32>(v + 0);
    __pc = 29;
    }
    _ => { break; }
    }
    }
}
