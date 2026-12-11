pub fn g00eb60e0_fn_0(env: &mut Env, p: u32, arg1: i32, q: u32) -> i32 {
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
    __pc = if (!(((((((env.fix::<f32>((p + 0) + ((0 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((0 as u32) * 4)) as f64)) || ((env.fix::<f32>((p + 0) + ((1 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((1 as u32) * 4)) as f64))) || ((env.fix::<f32>((p + 0) + ((2 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((2 as u32) * 4)) as f64))) || ((env.fix::<f32>((p + 0) + ((3 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((3 as u32) * 4)) as f64))) || ((env.fix::<f32>((p + 0) + ((4 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((4 as u32) * 4)) as f64))) || ((env.fix::<f32>((p + 0) + ((5 as u32) * 4)) as f64) != (env.fix::<f32>((q + 0) + ((5 as u32) * 4)) as f64)))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
