pub fn g00a8a620_m_Distance_1(env: &mut Env, this_: u32, p: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(p + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(p + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(p + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))), (env.fix::<f32>(this_ + 12) as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00a8a620_fn_0(env: &mut Env, result: u32, first: u32, second: u32, planes: u32, epsilon: f32) -> u32 {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut n: i32 = 0;
    let mut plane: u32 = 0;
    let mut point: u32 = 0;
    let mut below: bool = false;
    let mut k: i32 = 0;
    let mut m: i32 = 0;
    let mut __pc: u32 = 24;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t8 = i;
    i = ((__t8) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if (env.fix::<bool>(result) && ((i as i32) < (env.fix::<i32>(planes + 4) as i32))) { 22 } else { 1 };
    }
    4 => {
    let __t4 = k;
    k = ((__t4) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if (env.fix::<bool>(result) && ((k as i32) < (m as i32))) { 9 } else { 2 };
    }
    6 => {
    let __t1 = below;
    env.set_fix::<bool>(result, __t1);
    __pc = 4;
    }
    7 => {
    let __t2 = (env.fix::<u32>(second + 0) + ((k as u32) * 16));
    point = __t2;
    let __t3 = (env.fix::<u32>(planes + 0) + ((i as u32) * 16));
    plane = __t3;
    let _ = __t3;
    below = (if (env.fix::<bool>(result) && ((g00a8a620_m_Distance_1(env, plane, point) as f64) < (epsilon as f64))) { true } else { false });
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    plane = (0 as u32);
    __pc = 8;
    }
    10 => {
    m = env.fix::<i32>(second + 4);
    __pc = 5;
    }
    11 => {
    __pc = if env.fix::<bool>(result) { 10 } else { 2 };
    }
    12 => {
    k = 0;
    __pc = 11;
    }
    13 => {
    let __t7 = j;
    j = ((__t7) + 1);
    __pc = 14;
    }
    14 => {
    __pc = if (env.fix::<bool>(result) && ((j as i32) < (n as i32))) { 19 } else { 12 };
    }
    15 => {
    let __t5 = below;
    env.set_fix::<bool>(result, __t5);
    __pc = 13;
    }
    16 => {
    below = (if (env.fix::<bool>(result) && ((g00a8a620_m_Distance_1(env, plane, point) as f64) < (epsilon as f64))) { true } else { false });
    __pc = 15;
    }
    17 => {
    let __t6 = (env.fix::<u32>(planes + 0) + ((i as u32) * 16));
    plane = __t6;
    __pc = 16;
    }
    18 => {
    point = (env.fix::<u32>(first + 0) + ((j as u32) * 16));
    __pc = 17;
    }
    19 => {
    plane = (0 as u32);
    __pc = 18;
    }
    20 => {
    n = env.fix::<i32>(first + 4);
    __pc = 14;
    }
    21 => {
    __pc = if env.fix::<bool>(result) { 20 } else { 12 };
    }
    22 => {
    j = 0;
    __pc = 21;
    }
    23 => {
    i = 0;
    __pc = 3;
    }
    24 => {
    let __t9 = true;
    env.set_fix::<bool>(result, __t9);
    __pc = 23;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
