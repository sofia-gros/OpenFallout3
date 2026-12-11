pub fn g0056fd20_fn_0(env: &mut Env, mut a: f32, mut b: f32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return a;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_mul((a as f64), (b as f64)) as f32);
    a = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((if ((b as f64) > (env.g::<f32>(147) as f64)) { env.x87_add(env.x87_mul((b as f64), (env.g::<f32>(146) as f64)), (env.g::<f32>(145) as f64)) } else { (0.0f32 as f64) }) as f32);
    b = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (if ((a as f64) < (env.g::<f32>(139) as f64)) { 0.0f32 } else { (if ((a as f64) < (env.g::<f32>(140) as f64)) { env.g::<f32>(142) } else { (if ((a as f64) < (env.g::<f32>(141) as f64)) { env.g::<f32>(143) } else { env.g::<f32>(144) }) }) });
    a = __t3;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
