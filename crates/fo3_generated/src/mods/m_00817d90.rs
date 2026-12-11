pub fn g00817d90_fn_0(env: &mut Env, box_: u32, direction: u32, pfParam: u32, pfSqrDistance: u32, axis0: i32, axis1: i32, axis2: i32, point: u32) -> () {
    let mut dir: f32 = 0.0;
    let mut delta: f32 = 0.0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4));
    env.set_fix::<f32>(((point + 0) + ((axis2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(pfSqrDistance) as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    env.set_fix::<f32>(pfSqrDistance, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub((env.fix::<f32>((point + 0) + ((axis2 as u32) * 4)) as f64), (env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4)) as f64)) as f32);
    delta = __t3;
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<f32>((point + 0) + ((axis2 as u32) * 4)) as f64) > (env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4)) as f64)) { 3 } else { 0 };
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t4 = ((-(env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(((point + 0) + ((axis2 as u32) * 4)), __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (env.x87_add((env.fix::<f32>(pfSqrDistance) as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    env.set_fix::<f32>(pfSqrDistance, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (env.x87_add((delta as f64), (env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4)) as f64)) as f32);
    delta = __t6;
    __pc = 7;
    }
    9 => {
    let __t7 = env.fix::<f32>((point + 0) + ((axis2 as u32) * 4));
    delta = __t7;
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>((point + 0) + ((axis2 as u32) * 4)) as f64) < (-(env.fix::<f32>((box_ + 48) + ((axis2 as u32) * 4)) as f64))) { 9 } else { 4 };
    }
    11 => {
    let __t8 = ((-(env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(((point + 0) + ((axis1 as u32) * 4)), __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = (env.x87_add((env.fix::<f32>(pfSqrDistance) as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    env.set_fix::<f32>(pfSqrDistance, __t9);
    __pc = 11;
    }
    13 => {
    let __t10 = (env.x87_add((delta as f64), (env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4)) as f64)) as f32);
    delta = __t10;
    __pc = 12;
    }
    14 => {
    let __t11 = env.fix::<f32>((point + 0) + ((axis1 as u32) * 4));
    delta = __t11;
    __pc = 13;
    }
    15 => {
    let __t12 = env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4));
    env.set_fix::<f32>(((point + 0) + ((axis1 as u32) * 4)), __t12);
    __pc = 10;
    }
    16 => {
    let __t13 = (env.x87_add((env.fix::<f32>(pfSqrDistance) as f64), env.x87_mul((delta as f64), (delta as f64))) as f32);
    env.set_fix::<f32>(pfSqrDistance, __t13);
    __pc = 15;
    }
    17 => {
    let __t14 = (env.x87_sub((env.fix::<f32>((point + 0) + ((axis1 as u32) * 4)) as f64), (env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4)) as f64)) as f32);
    delta = __t14;
    __pc = 16;
    }
    18 => {
    __pc = if ((env.fix::<f32>((point + 0) + ((axis1 as u32) * 4)) as f64) > (env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4)) as f64)) { 17 } else { 10 };
    }
    19 => {
    __pc = if ((env.fix::<f32>((point + 0) + ((axis1 as u32) * 4)) as f64) < (-(env.fix::<f32>((box_ + 48) + ((axis1 as u32) * 4)) as f64))) { 14 } else { 18 };
    }
    20 => {
    __pc = 19;
    }
    21 => {
    let __t15 = env.fix::<f32>((box_ + 48) + ((axis0 as u32) * 4));
    env.set_fix::<f32>(((point + 0) + ((axis0 as u32) * 4)), __t15);
    __pc = 20;
    }
    22 => {
    let __t16 = (env.x87_div(env.x87_sub((env.fix::<f32>((box_ + 48) + ((axis0 as u32) * 4)) as f64), (env.fix::<f32>((point + 0) + ((axis0 as u32) * 4)) as f64)), (dir as f64)) as f32);
    env.set_fix::<f32>(pfParam, __t16);
    __pc = 21;
    }
    23 => {
    dir = env.fix::<f32>((direction + 0) + ((axis0 as u32) * 4));
    __pc = 22;
    }
    _ => { break; }
    }
    }
}
