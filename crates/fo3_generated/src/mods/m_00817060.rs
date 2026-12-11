pub fn g00817060_fn_0(env: &mut Env, point: u32, box_: u32, outT0: u32, outT1: u32, outT2: u32) -> f32 {
    let mut sqrDist: f32 = 0.0;
    let vDiff: u32 = env.alloc(12);
    let mut delta: f32 = 0.0;
    let vClosest: u32 = env.alloc(12);
    let mut __pc: u32 = 38;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return sqrDist;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(vClosest + 8);
    env.set_fix::<f32>(outT2, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(vClosest + 4);
    env.set_fix::<f32>(outT1, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(vClosest + 0);
    env.set_fix::<f32>(outT0, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = ((-(env.fix::<f32>(box_ + 56) as f64)) as f32);
    env.set_fix::<f32>(vClosest + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t5;
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_add((env.fix::<f32>(vClosest + 8) as f64), (env.fix::<f32>(box_ + 56) as f64)) as f32);
    delta = __t6;
    __pc = 6;
    }
    8 => {
    let __t7 = env.fix::<f32>(box_ + 56);
    env.set_fix::<f32>(vClosest + 8, __t7);
    __pc = 4;
    }
    9 => {
    let __t8 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t8;
    __pc = 8;
    }
    10 => {
    let __t9 = (env.x87_sub((env.fix::<f32>(vClosest + 8) as f64), (env.fix::<f32>(box_ + 56) as f64)) as f32);
    delta = __t9;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<f32>(vClosest + 8) as f64) > (env.fix::<f32>(box_ + 56) as f64)) { 10 } else { 4 };
    }
    12 => {
    __pc = if ((env.fix::<f32>(vClosest + 8) as f64) < (-(env.fix::<f32>(box_ + 56) as f64))) { 7 } else { 11 };
    }
    13 => {
    let __t10 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(vDiff + 0) as f64), (env.fix::<f32>((box_ + 36) + 0) as f64)), env.x87_mul((env.fix::<f32>(vDiff + 4) as f64), (env.fix::<f32>((box_ + 36) + 4) as f64))), env.x87_mul((env.fix::<f32>(vDiff + 8) as f64), (env.fix::<f32>((box_ + 36) + 8) as f64))) as f32);
    env.set_fix::<f32>(vClosest + 8, __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = ((-(env.fix::<f32>(box_ + 52) as f64)) as f32);
    env.set_fix::<f32>(vClosest + 4, __t11);
    __pc = 13;
    }
    15 => {
    let __t12 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t12;
    __pc = 14;
    }
    16 => {
    let __t13 = (env.x87_add((env.fix::<f32>(vClosest + 4) as f64), (env.fix::<f32>(box_ + 52) as f64)) as f32);
    delta = __t13;
    __pc = 15;
    }
    17 => {
    let __t14 = env.fix::<f32>(box_ + 52);
    env.set_fix::<f32>(vClosest + 4, __t14);
    __pc = 13;
    }
    18 => {
    let __t15 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t15;
    __pc = 17;
    }
    19 => {
    let __t16 = (env.x87_sub((env.fix::<f32>(vClosest + 4) as f64), (env.fix::<f32>(box_ + 52) as f64)) as f32);
    delta = __t16;
    __pc = 18;
    }
    20 => {
    __pc = if ((env.fix::<f32>(vClosest + 4) as f64) > (env.fix::<f32>(box_ + 52) as f64)) { 19 } else { 13 };
    }
    21 => {
    __pc = if ((env.fix::<f32>(vClosest + 4) as f64) < (-(env.fix::<f32>(box_ + 52) as f64))) { 16 } else { 20 };
    }
    22 => {
    let __t17 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(vDiff + 0) as f64), (env.fix::<f32>((box_ + 24) + 0) as f64)), env.x87_mul((env.fix::<f32>(vDiff + 4) as f64), (env.fix::<f32>((box_ + 24) + 4) as f64))), env.x87_mul((env.fix::<f32>(vDiff + 8) as f64), (env.fix::<f32>((box_ + 24) + 8) as f64))) as f32);
    env.set_fix::<f32>(vClosest + 4, __t17);
    __pc = 21;
    }
    23 => {
    let __t18 = ((-(env.fix::<f32>(box_ + 48) as f64)) as f32);
    env.set_fix::<f32>(vClosest + 0, __t18);
    __pc = 22;
    }
    24 => {
    let __t19 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t19;
    __pc = 23;
    }
    25 => {
    let __t20 = (env.x87_add((env.fix::<f32>(vClosest + 0) as f64), (env.fix::<f32>(box_ + 48) as f64)) as f32);
    delta = __t20;
    __pc = 24;
    }
    26 => {
    let __t21 = env.fix::<f32>(box_ + 48);
    env.set_fix::<f32>(vClosest + 0, __t21);
    __pc = 22;
    }
    27 => {
    let __t22 = (env.x87_add((sqrDist as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    sqrDist = __t22;
    __pc = 26;
    }
    28 => {
    let __t23 = (env.x87_sub((env.fix::<f32>(vClosest + 0) as f64), (env.fix::<f32>(box_ + 48) as f64)) as f32);
    delta = __t23;
    __pc = 27;
    }
    29 => {
    __pc = if ((env.fix::<f32>(vClosest + 0) as f64) > (env.fix::<f32>(box_ + 48) as f64)) { 28 } else { 22 };
    }
    30 => {
    __pc = if ((env.fix::<f32>(vClosest + 0) as f64) < (-(env.fix::<f32>(box_ + 48) as f64))) { 25 } else { 29 };
    }
    31 => {
    let __t24 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(vDiff + 0) as f64), (env.fix::<f32>((box_ + 12) + 0) as f64)), env.x87_mul((env.fix::<f32>(vDiff + 4) as f64), (env.fix::<f32>((box_ + 12) + 4) as f64))), env.x87_mul((env.fix::<f32>(vDiff + 8) as f64), (env.fix::<f32>((box_ + 12) + 8) as f64))) as f32);
    env.set_fix::<f32>(vClosest + 0, __t24);
    __pc = 30;
    }
    32 => {
    __pc = 31;
    }
    33 => {
    __pc = 32;
    }
    34 => {
    let __t25 = (env.x87_sub((env.fix::<f32>(point + 8) as f64), (env.fix::<f32>((box_ + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>(vDiff + 8, __t25);
    __pc = 33;
    }
    35 => {
    let __t26 = (env.x87_sub((env.fix::<f32>(point + 4) as f64), (env.fix::<f32>((box_ + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>(vDiff + 4, __t26);
    __pc = 34;
    }
    36 => {
    let __t27 = (env.x87_sub((env.fix::<f32>(point + 0) as f64), (env.fix::<f32>((box_ + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>(vDiff + 0, __t27);
    __pc = 35;
    }
    37 => {
    __pc = 36;
    }
    38 => {
    sqrDist = 0.0f32;
    __pc = 37;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
