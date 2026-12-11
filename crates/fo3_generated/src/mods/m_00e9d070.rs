pub fn g00e9d070_fn_0(env: &mut Env, fT: f32, a: u32, p0: u32, b: u32, p1: u32) -> bool {
    let mut na: u32 = 0;
    let mut nb: u32 = 0;
    let mut fDot: f32 = 0.0;
    let vDelta: u32 = env.alloc(12);
    let mut fT2: f32 = 0.0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<f32>(a + 16) as f64) <= env.x87_sub(env.x87_mul((fT2 as f64), (fT as f64)), (env.fix::<f32>(b + 16) as f64)));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((fT2 as f64) <= (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    fT2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(na + 0) as f64), (env.fix::<f32>(vDelta + 0) as f64)), env.x87_mul((env.fix::<f32>(na + 4) as f64), (env.fix::<f32>(vDelta + 4) as f64))), env.x87_mul((env.fix::<f32>(na + 8) as f64), (env.fix::<f32>(vDelta + 8) as f64))) as f32);
    __pc = 3;
    }
    5 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(p1 + 8) as f64), (env.fix::<f32>(p0 + 8) as f64)) as f32);
    env.set_fix::<f32>(vDelta + 8, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(p1 + 4) as f64), (env.fix::<f32>(p0 + 4) as f64)) as f32);
    env.set_fix::<f32>(vDelta + 4, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(p1 + 0) as f64), (env.fix::<f32>(p0 + 0) as f64)) as f32);
    env.set_fix::<f32>(vDelta + 0, __t3);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    return true;
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>(a + 16) as f64) <= (-(env.fix::<f32>(b + 16) as f64))) { 9 } else { 8 };
    }
    11 => {
    return true;
    __pc = 10;
    }
    12 => {
    __pc = if ((fDot as f64) > ((-(0.999999f32 as f64)) as f64)) { 11 } else { 10 };
    }
    13 => {
    fDot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(nb + 4) as f64), (env.fix::<f32>(na + 4) as f64)), env.x87_mul((env.fix::<f32>(na + 0) as f64), (env.fix::<f32>((b + 4) + 0) as f64))), env.x87_mul((env.fix::<f32>(nb + 8) as f64), (env.fix::<f32>(na + 8) as f64))) as f32);
    __pc = 12;
    }
    14 => {
    nb = (b + 4);
    __pc = 13;
    }
    15 => {
    na = (a + 4);
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return false;
}
