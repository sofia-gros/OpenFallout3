pub fn g00e9cf50_fn_1(env: &mut Env, l: u32, r: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(l + 0) as f64), (env.fix::<f32>(r + 0) as f64)), env.x87_mul((env.fix::<f32>(l + 4) as f64), (env.fix::<f32>(r + 4) as f64))), env.x87_mul((env.fix::<f32>(l + 8) as f64), (env.fix::<f32>(r + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e9cf50_fn_0(env: &mut Env, afScale: f32, apPlane: u32, apStart: u32, b: u32, apEnd: u32) -> bool {
    let mut dist: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut d2: f32 = 0.0;
    let v: u32 = env.alloc(12);
    let mut fDot: f32 = 0.0;
    let mut e: f32 = 0.0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((e as f64) <= (dist as f64)) || ((d2 as f64) >= (e as f64)));
    __pc = 0;
    }
    2 => {
    e = ((-env.x87_add(env.x87_mul((fDot as f64), (afScale as f64)), (env.fix::<f32>(b + 56) as f64))) as f32);
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((fDot as f64) <= (0.0f32 as f64)) { 3 } else { 2 };
    }
    5 => {
    fDot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((apPlane + 4) + 0) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((apPlane + 4) + 4) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((apPlane + 4) + 8) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    __pc = 4;
    }
    6 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(apEnd + 8) as f64), (env.fix::<f32>(apStart + 8) as f64)) as f32);
    env.set_fix::<f32>(v + 8, __t1);
    __pc = 5;
    }
    7 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(apEnd + 4) as f64), (env.fix::<f32>(apStart + 4) as f64)) as f32);
    env.set_fix::<f32>(v + 4, __t2);
    __pc = 6;
    }
    8 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(apEnd + 0) as f64), (env.fix::<f32>(apStart + 0) as f64)) as f32);
    env.set_fix::<f32>(v + 0, __t3);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    return true;
    __pc = 9;
    }
    11 => {
    __pc = if ((d2 as f64) >= (t as f64)) { 10 } else { 9 };
    }
    12 => {
    let __t4 = (env.x87_add((d2 as f64), (dist as f64)) as f32);
    d2 = __t4;
    __pc = 11;
    }
    13 => {
    d2 = g00e9cf50_fn_1(env, (b + 44), (apPlane + 4));
    __pc = 12;
    }
    14 => {
    return true;
    __pc = 13;
    }
    15 => {
    __pc = if ((dist as f64) >= (t as f64)) { 14 } else { 13 };
    }
    16 => {
    t = ((-(env.fix::<f32>(b + 56) as f64)) as f32);
    __pc = 15;
    }
    17 => {
    let __t5 = (env.x87_sub((dist as f64), (env.fix::<f32>(apPlane + 16) as f64)) as f32);
    dist = __t5;
    __pc = 16;
    }
    18 => {
    dist = g00e9cf50_fn_1(env, (b + 32), (apPlane + 4));
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return false;
}
