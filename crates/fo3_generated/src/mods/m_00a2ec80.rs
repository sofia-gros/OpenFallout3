pub fn g00a2ec80_fn_0(env: &mut Env, av: u32, ap: u32, ad: u32) -> i32 {
    let mut i: i32 = 0;
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let ea: u32 = env.alloc(16);
    let eb: u32 = env.alloc(16);
    let d: u32 = env.alloc(16);
    let n: u32 = env.alloc(16);
    let mut da: f32 = 0.0;
    let mut db: f32 = 0.0;
    let mut na: f32 = 0.0;
    let mut nb: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 34;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return 2;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(ad + ((2 as u32) * 4)) as f64) > (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(ad + ((1 as u32) * 4)) as f64) > (0.0f32 as f64)) { 4 } else { 3 };
    }
    6 => {
    return 0;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>(ad + ((0 as u32) * 4)) as f64) > (0.0f32 as f64)) { 6 } else { 5 };
    }
    8 => {
    let __t15 = i;
    i = ((__t15) + 1);
    __pc = 9;
    }
    9 => {
    __pc = if ((i as i32) < (3 as i32)) { 33 } else { 7 };
    }
    10 => {
    let __t1 = env.g::<f32>(2);
    env.set_fix::<f32>((ad + ((b as u32) * 4)), __t1);
    __pc = 8;
    }
    11 => {
    let __t2 = env.g::<f32>(2);
    env.set_fix::<f32>((ad + ((a as u32) * 4)), __t2);
    __pc = 8;
    }
    12 => {
    __pc = if ((s as f64) < (0.0f32 as f64)) { 10 } else { 11 };
    }
    13 => {
    s = (env.x87_sub(env.x87_mul((da as f64), (nb as f64)), env.x87_mul((db as f64), (na as f64))) as f32);
    __pc = 12;
    }
    14 => {
    nb = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(n + 0) as f64), (env.fix::<f32>(eb + 0) as f64)), env.x87_mul((env.fix::<f32>(n + 4) as f64), (env.fix::<f32>(eb + 4) as f64))), env.x87_mul((env.fix::<f32>(n + 8) as f64), (env.fix::<f32>(eb + 8) as f64))) as f32);
    __pc = 13;
    }
    15 => {
    na = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(n + 0) as f64), (env.fix::<f32>(ea + 0) as f64)), env.x87_mul((env.fix::<f32>(n + 4) as f64), (env.fix::<f32>(ea + 4) as f64))), env.x87_mul((env.fix::<f32>(n + 8) as f64), (env.fix::<f32>(ea + 8) as f64))) as f32);
    __pc = 14;
    }
    16 => {
    db = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(d + 0) as f64), (env.fix::<f32>(eb + 0) as f64)), env.x87_mul((env.fix::<f32>(d + 4) as f64), (env.fix::<f32>(eb + 4) as f64))), env.x87_mul((env.fix::<f32>(d + 8) as f64), (env.fix::<f32>(eb + 8) as f64))) as f32);
    __pc = 15;
    }
    17 => {
    da = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(d + 0) as f64), (env.fix::<f32>(ea + 0) as f64)), env.x87_mul((env.fix::<f32>(d + 4) as f64), (env.fix::<f32>(ea + 4) as f64))), env.x87_mul((env.fix::<f32>(d + 8) as f64), (env.fix::<f32>(ea + 8) as f64))) as f32);
    __pc = 16;
    }
    18 => {
    let __t3 = (env.x87_sub((env.fix::<f32>((av + ((3 as u32) * 16)) + 8) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 8) as f64)) as f32);
    env.set_fix::<f32>(n + 8, __t3);
    __pc = 17;
    }
    19 => {
    let __t4 = (env.x87_sub((env.fix::<f32>((av + ((3 as u32) * 16)) + 4) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 4) as f64)) as f32);
    env.set_fix::<f32>(n + 4, __t4);
    __pc = 18;
    }
    20 => {
    let __t5 = (env.x87_sub((env.fix::<f32>((av + ((3 as u32) * 16)) + 0) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 0) as f64)) as f32);
    env.set_fix::<f32>(n + 0, __t5);
    __pc = 19;
    }
    21 => {
    let __t6 = (env.x87_sub((env.fix::<f32>(ap + 8) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t6);
    __pc = 20;
    }
    22 => {
    let __t7 = (env.x87_sub((env.fix::<f32>(ap + 4) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t7);
    __pc = 21;
    }
    23 => {
    let __t8 = (env.x87_sub((env.fix::<f32>(ap + 0) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t8);
    __pc = 22;
    }
    24 => {
    let __t9 = (env.x87_sub((env.fix::<f32>((av + ((b as u32) * 16)) + 8) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 8) as f64)) as f32);
    env.set_fix::<f32>(eb + 8, __t9);
    __pc = 23;
    }
    25 => {
    let __t10 = (env.x87_sub((env.fix::<f32>((av + ((b as u32) * 16)) + 4) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 4) as f64)) as f32);
    env.set_fix::<f32>(eb + 4, __t10);
    __pc = 24;
    }
    26 => {
    let __t11 = (env.x87_sub((env.fix::<f32>((av + ((b as u32) * 16)) + 0) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 0) as f64)) as f32);
    env.set_fix::<f32>(eb + 0, __t11);
    __pc = 25;
    }
    27 => {
    let __t12 = (env.x87_sub((env.fix::<f32>((av + ((a as u32) * 16)) + 8) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 8) as f64)) as f32);
    env.set_fix::<f32>(ea + 8, __t12);
    __pc = 26;
    }
    28 => {
    let __t13 = (env.x87_sub((env.fix::<f32>((av + ((a as u32) * 16)) + 4) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 4) as f64)) as f32);
    env.set_fix::<f32>(ea + 4, __t13);
    __pc = 27;
    }
    29 => {
    let __t14 = (env.x87_sub((env.fix::<f32>((av + ((a as u32) * 16)) + 0) as f64), (env.fix::<f32>((av + ((i as u32) * 16)) + 0) as f64)) as f32);
    env.set_fix::<f32>(ea + 0, __t14);
    __pc = 28;
    }
    30 => {
    __pc = 29;
    }
    31 => {
    __pc = if (((env.fix::<f32>(ad + ((a as u32) * 4)) as f64) >= (0.0f32 as f64)) && ((env.fix::<f32>(ad + ((b as u32) * 4)) as f64) >= (0.0f32 as f64))) { 30 } else { 8 };
    }
    32 => {
    b = (env.cell::<i8>(0, ((i as u32) * 1) as usize) as i32);
    __pc = 31;
    }
    33 => {
    a = (env.cell::<i8>(1, ((i as u32) * 1) as usize) as i32);
    __pc = 32;
    }
    34 => {
    i = 0;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
