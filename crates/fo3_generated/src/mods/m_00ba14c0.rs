pub fn g00ba14c0_fn_0(env: &mut Env, start: f32, count: u16, x: f32, z: f32, p: f32, base: f32, out1: u32, out2: u32, out3: u32, out4: u32) -> () {
    let mut inv: f32 = 0.0;
    let mut w: f32 = 0.0;
    let mut k: i32 = 0;
    let mut frac: f32 = 0.0;
    let mut i: u16 = 0;
    let mut rem: f32 = 0.0;
    let mut v: i16 = 0;
    let mut a1: f32 = 0.0;
    let mut den: f64 = 0.0;
    let mut u: f32 = 0.0;
    let mut range: f64 = 0.0;
    let mut e1: f32 = 0.0;
    let mut v2: f32 = 0.0;
    let mut __pc: u32 = 30;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((((env.x87_sub((1.0f32 as f64), (v2 as f64))).powf((p as f64)) as f64) * (range as f64)) as f64) + (base as f64)) as f32);
    env.set_fix::<f32>(out2, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (i as i16);
    env.set_fix::<i16>(out4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 1.0f32;
    v2 = __t3;
    __pc = 2;
    }
    4 => {
    __pc = if (!((v2 as f64) < (1.0f32 as f64))) { 3 } else { 2 };
    }
    5 => {
    v2 = (((a1 as f64) / (den as f64)) as f32);
    __pc = 4;
    }
    6 => {
    let __t4 = (((((((e1 as f64)).powf((p as f64)) as f64) * (range as f64)) as f64) + (base as f64)) as f32);
    env.set_fix::<f32>(out1, __t4);
    __pc = 5;
    }
    7 => {
    e1 = (env.x87_sub((1.0f32 as f64), (u as f64)) as f32);
    __pc = 6;
    }
    8 => {
    let __t5 = (((i as i32) - (1 as i32)) as i16);
    env.set_fix::<i16>(out3, __t5);
    __pc = 7;
    }
    9 => {
    range = ((255.0f64 as f64) - (base as f64));
    __pc = 8;
    }
    10 => {
    let __t6 = 1.0f32;
    u = __t6;
    __pc = 9;
    }
    11 => {
    __pc = if (!((u as f64) < (1.0f32 as f64))) { 10 } else { 9 };
    }
    12 => {
    u = (((1.0f32 as f64) - (((env.x87_sub((a1 as f64), (z as f64)) as f64) / (den as f64)) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    den = ((1.0f64 as f64) - (z as f64));
    __pc = 12;
    }
    14 => {
    a1 = (env.x87_sub((1.0f32 as f64), env.x87_div(env.x87_sub((x as f64), (rem as f64)), env.x87_mul((2.0f32 as f64), (x as f64)))) as f32);
    __pc = 13;
    }
    15 => {
    return;
    __pc = 14;
    }
    16 => {
    let __t7 = ((-1) as i16);
    env.set_fix::<i16>(out4, __t7);
    __pc = 15;
    }
    17 => {
    let __t8 = 255.0f32;
    env.set_fix::<f32>(out2, __t8);
    __pc = 16;
    }
    18 => {
    let __t9 = (if ((env.fix::<i16>(out3) as i16) < ((((count as i32) - (1 as i32)) as i16) as i16)) { env.fix::<i16>(out3) } else { (((count as i32) - (1 as i32)) as i16) });
    env.set_fix::<i16>(out3, __t9);
    __pc = 17;
    }
    19 => {
    let __t10 = v;
    env.set_fix::<i16>(out3, __t10);
    __pc = 18;
    }
    20 => {
    v = ((env.x87_to_i64(env.x87_mul(env.x87_sub((1.0f32 as f64), (start as f64)), ((count as f32) as f64))) as i32) as i16);
    __pc = 19;
    }
    21 => {
    let __t11 = base;
    env.set_fix::<f32>(out1, __t11);
    __pc = 20;
    }
    22 => {
    __pc = if ((((i as i32) == (0 as i32)) || ((i as u16) == (count as u16))) || (((rem).abs() as f64) > (x as f64))) { 21 } else { 14 };
    }
    23 => {
    rem = (env.x87_sub(env.x87_sub((1.0f32 as f64), (start as f64)), env.x87_mul(((i as f32) as f64), (inv as f64))) as f32);
    __pc = 22;
    }
    24 => {
    i = (k as u16);
    __pc = 23;
    }
    25 => {
    let __t12 = k;
    k = ((__t12) + 1);
    __pc = 24;
    }
    26 => {
    __pc = if ((frac as f64) >= (0.5f32 as f64)) { 25 } else { 24 };
    }
    27 => {
    frac = (env.x87_sub((w as f64), env.r24((k) as f64)) as f32);
    __pc = 26;
    }
    28 => {
    k = (env.x87_to_i64((w as f64)) as i32);
    __pc = 27;
    }
    29 => {
    w = (env.x87_div(env.x87_sub((1.0f32 as f64), (start as f64)), (inv as f64)) as f32);
    __pc = 28;
    }
    30 => {
    inv = (env.x87_div((1.0f32 as f64), ((count as f32) as f64)) as f32);
    __pc = 29;
    }
    _ => { break; }
    }
    }
}
