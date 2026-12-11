pub fn g00eb4490_fn_0(env: &mut Env, apBox: u32, apPoint: u32, afSquaredDistance: u32) -> () {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((-(env.fix::<f32>(apBox + 56) as f64)) as f32);
    env.set_fix::<f32>(apPoint + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(apBox + 56) as f64), (env.fix::<f32>(apPoint + 8) as f64)) as f32);
    d = __t3;
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(apBox + 56);
    env.set_fix::<f32>(apPoint + 8, __t4);
    __pc = 0;
    }
    5 => {
    let __t5 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_sub((env.fix::<f32>(apPoint + 8) as f64), (env.fix::<f32>(apBox + 56) as f64)) as f32);
    d = __t6;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>(apPoint + 8) as f64) > (env.fix::<f32>(apBox + 56) as f64)) { 6 } else { 0 };
    }
    8 => {
    __pc = if ((env.fix::<f32>(apPoint + 8) as f64) < (-(env.fix::<f32>(apBox + 56) as f64))) { 3 } else { 7 };
    }
    9 => {
    let __t7 = ((-(env.fix::<f32>(apBox + 52) as f64)) as f32);
    env.set_fix::<f32>(apPoint + 4, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = (env.x87_add((env.fix::<f32>(apBox + 52) as f64), (env.fix::<f32>(apPoint + 4) as f64)) as f32);
    d = __t9;
    __pc = 10;
    }
    12 => {
    let __t10 = env.fix::<f32>(apBox + 52);
    env.set_fix::<f32>(apPoint + 4, __t10);
    __pc = 8;
    }
    13 => {
    let __t11 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = (env.x87_sub((env.fix::<f32>(apPoint + 4) as f64), (env.fix::<f32>(apBox + 52) as f64)) as f32);
    d = __t12;
    __pc = 13;
    }
    15 => {
    __pc = if ((env.fix::<f32>(apPoint + 4) as f64) > (env.fix::<f32>(apBox + 52) as f64)) { 14 } else { 8 };
    }
    16 => {
    __pc = if ((env.fix::<f32>(apPoint + 4) as f64) < (-(env.fix::<f32>(apBox + 52) as f64))) { 11 } else { 15 };
    }
    17 => {
    let __t13 = ((-(env.fix::<f32>(apBox + 48) as f64)) as f32);
    env.set_fix::<f32>(apPoint + 0, __t13);
    __pc = 16;
    }
    18 => {
    let __t14 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t14);
    __pc = 17;
    }
    19 => {
    let __t15 = (env.x87_add((env.fix::<f32>(apBox + 48) as f64), (env.fix::<f32>(apPoint + 0) as f64)) as f32);
    d = __t15;
    __pc = 18;
    }
    20 => {
    let __t16 = env.fix::<f32>(apBox + 48);
    env.set_fix::<f32>(apPoint + 0, __t16);
    __pc = 16;
    }
    21 => {
    let __t17 = (env.x87_add((env.fix::<f32>(afSquaredDistance) as f64), env.x87_mul((d as f64), (d as f64))) as f32);
    env.set_fix::<f32>(afSquaredDistance, __t17);
    __pc = 20;
    }
    22 => {
    let __t18 = (env.x87_sub((env.fix::<f32>(apPoint + 0) as f64), (env.fix::<f32>(apBox + 48) as f64)) as f32);
    d = __t18;
    __pc = 21;
    }
    23 => {
    __pc = if ((env.fix::<f32>(apPoint + 0) as f64) > (env.fix::<f32>(apBox + 48) as f64)) { 22 } else { 16 };
    }
    24 => {
    __pc = if ((env.fix::<f32>(apPoint + 0) as f64) < (-(env.fix::<f32>(apBox + 48) as f64))) { 19 } else { 23 };
    }
    25 => {
    __pc = 24;
    }
    _ => { break; }
    }
    }
}
