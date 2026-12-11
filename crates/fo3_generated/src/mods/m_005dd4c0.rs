pub fn g005dd4c0_fn_0(env: &mut Env, a: u32, b: u32, c: u32, p: u32) -> bool {
    let mut d1: f32 = 0.0;
    let mut d2: f32 = 0.0;
    let mut d3: f32 = 0.0;
    let mut e: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((0.0f32 as f64) > env.x87_mul((d3 as f64), (e as f64))) { 2 } else { 1 };
    }
    4 => {
    e = (env.x87_sub(env.x87_add((d2 as f64), (d3 as f64)), (d1 as f64)) as f32);
    __pc = 3;
    }
    5 => {
    d3 = (env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(p + 4) as f64), (env.fix::<f32>(a + 4) as f64)), env.x87_sub((env.fix::<f32>(c + 0) as f64), (env.fix::<f32>(a + 0) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(c + 4) as f64), (env.fix::<f32>(a + 4) as f64)), env.x87_sub((env.fix::<f32>(p + 0) as f64), (env.fix::<f32>(a + 0) as f64)))) as f32);
    __pc = 4;
    }
    6 => {
    __pc = if ((0.0f32 as f64) >= env.x87_mul((d1 as f64), (d2 as f64))) { 5 } else { 1 };
    }
    7 => {
    d2 = (env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(b + 4) as f64), (env.fix::<f32>(c + 4) as f64)), env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(c + 0) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(b + 0) as f64), (env.fix::<f32>(c + 0) as f64)), env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(c + 4) as f64)))) as f32);
    __pc = 6;
    }
    8 => {
    d1 = (env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(p + 0) as f64)), env.x87_sub((env.fix::<f32>(b + 4) as f64), (env.fix::<f32>(p + 4) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(p + 4) as f64)), env.x87_sub((env.fix::<f32>(b + 0) as f64), (env.fix::<f32>(p + 0) as f64)))) as f32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}
