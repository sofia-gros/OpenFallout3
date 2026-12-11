pub fn g00a6dc30_fn_0(env: &mut Env, t: f32, fCos: f32) -> f32 {
    let mut fFactor: f32 = 0.0;
    let mut fK: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((t as f64) * (((((((env.x87_mul((fK as f64), (t as f64)) as f64) * (((env.x87_mul((2.0f32 as f64), (t as f64)) as f64) - (3.0f64 as f64)) as f64)) as f64) + (1.0f32 as f64)) as f64) + (fK as f64)) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    fK = (((env.g::<f64>(1) as f64) * (fFactor as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_mul((fFactor as f64), (fFactor as f64)) as f32);
    fFactor = __t1;
    __pc = 2;
    }
    4 => {
    fFactor = (((1.0f32 as f64) - (((env.g::<f64>(2) as f64) * (fCos as f64)) as f64)) as f32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
