pub fn g00796060_fn_0(env: &mut Env, obj: u32, index: i32) -> f32 {
    let mut d: u32 = 0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_sub((env.fix::<f32>(d + 88) as f64), (v as f64)) as f32);
    __pc = 0;
    }
    2 => {
    return env.g::<f32>(47);
    __pc = 1;
    }
    3 => {
    __pc = if ((v as f64) == (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    v = env.fix::<f32>((d + 56) + ((index as u32) * 4));
    __pc = 3;
    }
    5 => {
    d = env.fix::<u32>(obj + 156);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
