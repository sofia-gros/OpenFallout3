pub fn g007b7a70_fn_0(env: &mut Env, x: f32, y: f32, mut v: f32, g: f32, high: bool) -> f32 {
    let mut disc: f32 = 0.0;
    let mut s: f32 = 0.0;
    let mut r1: f32 = 0.0;
    let mut r2: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.785398185f32;
    __pc = 0;
    }
    2 => {
    return (((r as f64)).atan() as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (if ((r1 as f64) > (r2 as f64)) { r1 } else { r2 });
    r = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = (if ((r1 as f64) < (r2 as f64)) { r1 } else { r2 });
    r = __t2;
    __pc = 2;
    }
    5 => {
    __pc = if high { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    r2 = (env.x87_div(env.x87_add((v as f64), (s as f64)), env.x87_mul((g as f64), (x as f64))) as f32);
    __pc = 6;
    }
    8 => {
    r1 = (env.x87_div(env.x87_sub((v as f64), (s as f64)), env.x87_mul((g as f64), (x as f64))) as f32);
    __pc = 7;
    }
    9 => {
    s = (((disc as f64)).sqrt() as f32);
    __pc = 8;
    }
    10 => {
    __pc = if ((disc as f64) > (0.0f32 as f64)) { 9 } else { 1 };
    }
    11 => {
    disc = (env.x87_sub(env.x87_mul((v as f64), (v as f64)), env.x87_mul((g as f64), env.x87_add(env.x87_mul(env.x87_mul((g as f64), (x as f64)), (x as f64)), env.x87_mul(env.x87_mul(env.r24((2) as f64), (y as f64)), (v as f64))))) as f32);
    __pc = 10;
    }
    12 => {
    let __t3 = (env.x87_mul((v as f64), (v as f64)) as f32);
    v = __t3;
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
