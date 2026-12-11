pub fn g00464d70_fn_0(env: &mut Env, a: u32, b: u32, tolerance: f32) -> i32 {
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((z as f64) <= (tolerance as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (z).abs();
    z = __t1;
    __pc = 3;
    }
    5 => {
    z = (env.x87_sub((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    __pc = 4;
    }
    6 => {
    __pc = if ((y as f64) <= (tolerance as f64)) { 5 } else { 1 };
    }
    7 => {
    let __t2 = (y).abs();
    y = __t2;
    __pc = 6;
    }
    8 => {
    y = (env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    __pc = 7;
    }
    9 => {
    __pc = if ((x as f64) <= (tolerance as f64)) { 8 } else { 1 };
    }
    10 => {
    let __t3 = (x).abs();
    x = __t3;
    __pc = 9;
    }
    11 => {
    x = (env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
