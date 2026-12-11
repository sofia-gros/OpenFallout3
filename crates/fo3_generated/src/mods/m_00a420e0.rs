pub fn g00a420e0_fn_0(env: &mut Env, a0: f32, a1: f32, p2: u32, a3: f32, a4: f32, p5: u32, a6: f32, a7: f32, p8: u32, p9: u32) -> () {
    let mut f: f32 = 0.0;
    let mut e: f32 = 0.0;
    let mut d: f32 = 0.0;
    let mut u: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut h: f32 = 0.0;
    let mut fTermM: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(p5) as f64), env.x87_div((u as f64), (e as f64))) as f32);
    env.set_fix::<f32>(p5, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(p2) as f64), env.x87_div((d as f64), (e as f64))) as f32);
    env.set_fix::<f32>(p2, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(p8) as f64), (d as f64)) as f32);
    env.set_fix::<f32>(p8, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((s as f64), (u as f64)) as f32);
    env.set_fix::<f32>(p9, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = s;
    env.set_fix::<f32>(p8, __t5);
    __pc = 4;
    }
    6 => {
    s = (((((((((((((h as f64) * (3.0f64 as f64)) as f64) * (r as f64)) as f64) + (((2.0f64 as f64) * (fTermM as f64)) as f64)) as f64) * (r as f64)) as f64) + (env.fix::<f32>(p2) as f64)) as f64) / (e as f64)) as f32);
    __pc = 5;
    }
    7 => {
    fTermM = (((((((f as f64) * (3.0f64 as f64)) as f64) - (((env.fix::<f32>(p2) as f64) * (2.0f64 as f64)) as f64)) as f64) - (env.fix::<f32>(p5) as f64)) as f32);
    __pc = 6;
    }
    8 => {
    h = (((((env.fix::<f32>(p2) as f64) - (((f as f64) * (2.0f64 as f64)) as f64)) as f64) + (env.fix::<f32>(p5) as f64)) as f32);
    __pc = 7;
    }
    9 => {
    r = (env.x87_div((d as f64), (e as f64)) as f32);
    __pc = 8;
    }
    10 => {
    u = (env.x87_sub((a4 as f64), (a6 as f64)) as f32);
    __pc = 9;
    }
    11 => {
    d = (env.x87_sub((a6 as f64), (a1 as f64)) as f32);
    __pc = 10;
    }
    12 => {
    e = (env.x87_sub((a4 as f64), (a1 as f64)) as f32);
    __pc = 11;
    }
    13 => {
    f = (env.x87_sub((a3 as f64), (a0 as f64)) as f32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
