pub fn g0081a060_m_Dot_1(env: &mut Env, this_: u32, b: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(b + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(b + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0081a060_m_Vec3f_2(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<f32>(this_ + 0, (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32));
    env.set_fix::<f32>(this_ + 4, (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32));
    env.set_fix::<f32>(this_ + 8, (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g0081a060_fn_0(env: &mut Env, apVertex0: u32, apVertex1: u32, apVertex2: u32, apPoint: u32, apBarycentric: u32) -> () {
    let p: u32 = env.alloc(12);
    let v1: u32 = env.alloc(12);
    let r: u32 = env.alloc(12);
    let mut d11: f32 = 0.0;
    let mut fDot01: f32 = 0.0;
    let mut fDot11: f32 = 0.0;
    let mut fDot02: f32 = 0.0;
    let mut fDot12: f32 = 0.0;
    let mut fInvDenom: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub(env.x87_sub((1.0f32 as f64), (s as f64)), (t as f64)) as f32);
    env.set_fix::<f32>(apBarycentric + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = t;
    env.set_fix::<f32>(apBarycentric + 4, __t2);
    __pc = 1;
    }
    3 => {
    t = (env.x87_mul(env.x87_sub(env.x87_mul((d11 as f64), (fDot12 as f64)), env.x87_mul((fDot01 as f64), (fDot02 as f64))), (fInvDenom as f64)) as f32);
    __pc = 2;
    }
    4 => {
    let __t3 = s;
    env.set_fix::<f32>(apBarycentric + 0, __t3);
    __pc = 3;
    }
    5 => {
    s = (env.x87_mul(env.x87_sub(env.x87_mul((fDot11 as f64), (fDot02 as f64)), env.x87_mul((fDot01 as f64), (fDot12 as f64))), (fInvDenom as f64)) as f32);
    __pc = 4;
    }
    6 => {
    fInvDenom = (env.x87_div((1.0f32 as f64), env.x87_sub(env.x87_mul((d11 as f64), (fDot11 as f64)), env.x87_mul((fDot01 as f64), (fDot01 as f64)))) as f32);
    __pc = 5;
    }
    7 => {
    fDot12 = g0081a060_m_Dot_1(env, v1, r);
    __pc = 6;
    }
    8 => {
    fDot02 = g0081a060_m_Dot_1(env, p, r);
    __pc = 7;
    }
    9 => {
    fDot11 = g0081a060_m_Dot_1(env, v1, v1);
    __pc = 8;
    }
    10 => {
    fDot01 = g0081a060_m_Dot_1(env, p, v1);
    __pc = 9;
    }
    11 => {
    d11 = g0081a060_m_Dot_1(env, p, p);
    __pc = 10;
    }
    12 => {
    g0081a060_m_Vec3f_2(env, r, apPoint, apVertex2);
    __pc = 11;
    }
    13 => {
    g0081a060_m_Vec3f_2(env, v1, apVertex1, apVertex2);
    __pc = 12;
    }
    14 => {
    g0081a060_m_Vec3f_2(env, p, apVertex0, apVertex2);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
