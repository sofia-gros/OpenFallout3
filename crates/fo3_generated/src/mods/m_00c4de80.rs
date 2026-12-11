pub fn g00c4de80_m_FUN_00aac1f0_0(env: &mut Env, this_: u32, x: f32, y: f32, A: i32, B: i32, C: i32) -> bool {
    let mut p: f32 = 0.0;
    let mut h: f32 = 0.0;
    let mut a: f32 = 0.0;
    let mut i: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut f: f32 = 0.0;
    let mut eb: f32 = 0.0;
    let mut cf: f32 = 0.0;
    let mut q: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut ba: f32 = 0.0;
    let mut k: f32 = 0.0;
    let mut l: f32 = 0.0;
    let mut c: f32 = 0.0;
    let mut e: f32 = 0.0;
    let mut j: u32 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((l as f64) <= (0.0f64 as f64)) && ((s as f64) <= (0.0f64 as f64))) && ((i as f64) <= (0.0f64 as f64)));
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_sub(env.x87_mul((cf as f64), (c as f64)), env.x87_mul((e as f64), (q as f64))) as f32);
    s = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_sub(env.x87_mul((h as f64), (f as f64)), env.x87_mul((k as f64), (p as f64))) as f32);
    i = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_sub(env.x87_mul((eb as f64), (b as f64)), env.x87_mul((a as f64), (ba as f64))) as f32);
    l = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_sub((y as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12)) + 4) as f64)) as f32);
    c = __t4;
    __pc = 4;
    }
    6 => {
    let __t5 = ((((x as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12)) + 0) as f64)) as f32);
    q = __t5;
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_sub((y as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12)) + 4) as f64)) as f32);
    b = __t6;
    __pc = 6;
    }
    8 => {
    let __t7 = ((((x as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12)) + 0) as f64)) as f32);
    ba = __t7;
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_sub((y as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12)) + 4) as f64)) as f32);
    f = __t8;
    __pc = 8;
    }
    10 => {
    let __t9 = ((((x as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12)) + 0) as f64)) as f32);
    p = __t9;
    __pc = 9;
    }
    11 => {
    let __t10 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12));
    j = __t10;
    let __t11 = (env.x87_sub((env.fix::<f32>(__t10 + 4) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12)) + 4) as f64)) as f32);
    k = __t11;
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    let __t12 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12));
    j = __t12;
    let __t13 = ((((env.fix::<f32>(__t12 + 0) as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12)) + 0) as f64)) as f32);
    h = __t13;
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    let __t14 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12));
    j = __t14;
    let __t15 = (env.x87_sub((env.fix::<f32>(__t14 + 4) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12)) + 4) as f64)) as f32);
    e = __t15;
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    let __t16 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((A as u32) * 12));
    j = __t16;
    let __t17 = ((((env.fix::<f32>(__t16 + 0) as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12)) + 0) as f64)) as f32);
    cf = __t17;
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    let __t18 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12));
    j = __t18;
    let __t19 = (env.x87_sub((env.fix::<f32>(__t18 + 4) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12)) + 4) as f64)) as f32);
    a = __t19;
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    21 => {
    let __t20 = ((((env.fix::<f32>(j + 0) as f64) as f64) - (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((B as u32) * 12)) + 0) as f64)) as f32);
    eb = __t20;
    __pc = 20;
    }
    22 => {
    j = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((C as u32) * 12));
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return false;
}
