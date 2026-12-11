pub fn g00a00dd0_fn_0(env: &mut Env, self_: u32, a: f32, b: f32) -> f32 {
    let mut r: f32 = 0.0;
    let mut d: f32 = 0.0;
    let mut u: f32 = 0.0;
    let mut w: f32 = 0.0;
    let mut lim: f32 = 0.0;
    let mut m: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return z;
    __pc = 0;
    }
    2 => {
    let __t1 = t;
    env.set_fix::<f32>(self_ + 16, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = r;
    t = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = env.g::<f32>(61);
    t = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.g::<f32>(61) as f64) > (r as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    let __t4 = (env.x87_add((z as f64), (u as f64)) as f32);
    z = __t4;
    __pc = 6;
    }
    8 => {
    let __t5 = (env.x87_sub((r as f64), (u as f64)) as f32);
    r = __t5;
    __pc = 7;
    }
    9 => {
    __pc = if ((u as f64) > env.x87_add((w as f64), env.x87_mul((2.0f32 as f64), (m as f64)))) { 8 } else { 6 };
    }
    10 => {
    z = (env.x87_sub((d as f64), (m as f64)) as f32);
    __pc = 9;
    }
    11 => {
    let __t6 = (env.x87_add((r as f64), (m as f64)) as f32);
    r = __t6;
    __pc = 10;
    }
    12 => {
    m = (if ((lim as f64) < (w as f64)) { lim } else { w });
    __pc = 11;
    }
    13 => {
    lim = (env.x87_mul((-(env.g::<f32>(60) as f64)), (r as f64)) as f32);
    __pc = 12;
    }
    14 => {
    w = (env.x87_mul((env.g::<f32>(59) as f64), (b as f64)) as f32);
    __pc = 13;
    }
    15 => {
    u = (env.x87_sub((-(env.fix::<f32>(self_ + 4) as f64)), (d as f64)) as f32);
    __pc = 14;
    }
    16 => {
    d = (env.x87_sub((a as f64), (r as f64)) as f32);
    __pc = 15;
    }
    17 => {
    r = env.fix::<f32>(self_ + 16);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
