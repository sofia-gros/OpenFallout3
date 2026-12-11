pub fn g00954db0_fn_0(env: &mut Env, x: f32, y: f32) -> f32 {
    let mut ax: f32 = 0.0;
    let mut ay: f32 = 0.0;
    let mut t: f32 = 0.0;
    let mut result: f32 = 0.0;
    let mut tCopy: f32 = 0.0;
    let mut partial: f32 = 0.0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((-(result as f64)) as f32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((x as f64) < (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = (((env.g::<f64>(156) as f64) - (result as f64)) as f32);
    result = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((y as f64) < (0.0f32 as f64)) { 4 } else { 3 };
    }
    6 => {
    let __t3 = (((partial as f64) - (((t as f64) * (((t as f64) * (((t as f64) * (env.g::<f64>(154) as f64)) as f64)) as f64)) as f64)) as f32);
    result = __t3;
    __pc = 5;
    }
    7 => {
    partial = (((tCopy as f64) - (((((t as f64) * (env.g::<f64>(153) as f64)) as f64) * (t as f64)) as f64)) as f32);
    __pc = 6;
    }
    8 => {
    tCopy = t;
    __pc = 7;
    }
    9 => {
    let __t4 = (env.x87_div((ax as f64), ((((ay as f64) + (env.g::<f64>(152) as f64)) as f32) as f64)) as f32);
    t = __t4;
    __pc = 8;
    }
    10 => {
    let __t5 = (((env.g::<f64>(155) as f64) - (result as f64)) as f32);
    result = __t5;
    __pc = 5;
    }
    11 => {
    let __t6 = (((partial as f64) - (((t as f64) * (((t as f64) * (((t as f64) * (env.g::<f64>(154) as f64)) as f64)) as f64)) as f64)) as f32);
    result = __t6;
    __pc = 10;
    }
    12 => {
    partial = (((tCopy as f64) - (((((t as f64) * (env.g::<f64>(153) as f64)) as f64) * (t as f64)) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    tCopy = t;
    __pc = 12;
    }
    14 => {
    let __t7 = (env.x87_div((ay as f64), ((((ax as f64) + (env.g::<f64>(152) as f64)) as f32) as f64)) as f32);
    t = __t7;
    __pc = 13;
    }
    15 => {
    __pc = if ((ax as f64) <= (ay as f64)) { 9 } else { 14 };
    }
    16 => {
    __pc = 15;
    }
    17 => {
    ay = (y).abs();
    __pc = 16;
    }
    18 => {
    ax = (x).abs();
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
