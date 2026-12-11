pub fn g00d5ad60_fn_0(env: &mut Env, self_: u32, other: u32, threshold: f32) -> u8 {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((d as f64) < (threshold as f64))) as u8);
    __pc = 0;
    }
    2 => {
    let __t1 = (d).abs();
    d = __t1;
    __pc = 1;
    }
    3 => {
    d = (env.x87_sub((env.fix::<f32>(other) as f64), (env.fix::<f32>(self_ + 0) as f64)) as f32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
