pub fn g00a2c7a0_fn_1(env: &mut Env, key: u32, prev: f32, next: f32, prevLen: f32, nextLen: f32) -> () {
    let mut fDeltaPrev: f32 = 0.0;
    let mut fDeltaNext: f32 = 0.0;
    let mut fOpBias: f32 = 0.0;
    let mut fOmBias: f32 = 0.0;
    let mut fOmTension: f32 = 0.0;
    let mut fOpContinuity: f32 = 0.0;
    let mut a: f32 = 0.0;
    let mut fOmContinuity: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut adj: f32 = 0.0;
    let mut ds: f32 = 0.0;
    let mut dd: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul(env.x87_mul((nextLen as f64), (adj as f64)), (dd as f64)) as f32);
    env.set_fix::<f32>(key + 24, __t1);
    __pc = 0;
    }
    2 => {
    dd = (env.x87_add(env.x87_mul(env.x87_mul((a as f64), (fOpBias as f64)), (fDeltaPrev as f64)), env.x87_mul(env.x87_mul((b as f64), (fOmBias as f64)), (fDeltaNext as f64))) as f32);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_mul(env.x87_mul((prevLen as f64), (adj as f64)), (ds as f64)) as f32);
    env.set_fix::<f32>(key + 20, __t2);
    __pc = 2;
    }
    4 => {
    ds = (env.x87_add(env.x87_mul(env.x87_mul((b as f64), (fOpBias as f64)), (fDeltaPrev as f64)), env.x87_mul(env.x87_mul((a as f64), (fOmBias as f64)), (fDeltaNext as f64))) as f32);
    __pc = 3;
    }
    5 => {
    adj = (((env.g::<f64>(20) as f64) / (env.x87_add((prevLen as f64), (nextLen as f64)) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    b = (env.x87_mul((fOmTension as f64), (fOmContinuity as f64)) as f32);
    __pc = 5;
    }
    7 => {
    fOmContinuity = (env.x87_sub((1.0f32 as f64), (env.fix::<f32>(key + 12) as f64)) as f32);
    __pc = 6;
    }
    8 => {
    a = (env.x87_mul((fOpContinuity as f64), (fOmTension as f64)) as f32);
    __pc = 7;
    }
    9 => {
    fOpContinuity = (env.x87_add((env.fix::<f32>(key + 12) as f64), (1.0f32 as f64)) as f32);
    __pc = 8;
    }
    10 => {
    fOmTension = (((env.x87_sub((1.0f32 as f64), (env.fix::<f32>(key + 8) as f64)) as f64) * (env.g::<f64>(59) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    fOmBias = (env.x87_sub((1.0f32 as f64), (env.fix::<f32>(key + 16) as f64)) as f32);
    __pc = 10;
    }
    12 => {
    fOpBias = (env.x87_add((env.fix::<f32>(key + 16) as f64), (1.0f32 as f64)) as f32);
    __pc = 11;
    }
    13 => {
    fDeltaNext = (env.x87_sub((next as f64), (env.fix::<f32>(key + 4) as f64)) as f32);
    __pc = 12;
    }
    14 => {
    fDeltaPrev = (env.x87_sub((env.fix::<f32>(key + 4) as f64), (prev as f64)) as f32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g00a2c7a0_fn_0(env: &mut Env, keys: u32, count: u32) -> () {
    let mut n: u32 = 0;
    let mut p: u32 = 0;
    let mut c: u32 = 0;
    let mut q: u32 = 0;
    let mut i: u32 = 0;
    let mut last: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    last = env.ptr_add(keys, (((n as i64)) * 28));
    __pc = 1;
    }
    3 => {
    i = ((count as u32) - (2 as u32));
    __pc = 2;
    }
    4 => {
    c = ((c) - 1);
    __pc = if ((((c) - 1) as u32) != (0 as u32)) { 7 } else { 3 };
    }
    5 => {
    let __t1 = q;
    p = __t1;
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    q = env.ptr_add(p, (((1 as i64)) * 28));
    __pc = 6;
    }
    8 => {
    c = ((n as u32) - (1 as u32));
    __pc = 7;
    }
    9 => {
    p = keys;
    __pc = 8;
    }
    10 => {
    __pc = if ((n as u32) > (1 as u32)) { 9 } else { 3 };
    }
    11 => {
    n = ((count as u32) - (1 as u32));
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    return;
    __pc = 12;
    }
    14 => {
    __pc = if ((count as u32) < (2 as u32)) { 13 } else { 12 };
    }
    _ => { break; }
    }
    }
}
