pub fn g00465120_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 3;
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
    __pc = if ((((env.fix::<f32>(a + 0) as f64) == (env.fix::<f32>(b + 0) as f64)) && ((env.fix::<f32>(a + 4) as f64) == (env.fix::<f32>(b + 4) as f64))) && ((env.fix::<f32>(a + 8) as f64) == (env.fix::<f32>(b + 8) as f64))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
