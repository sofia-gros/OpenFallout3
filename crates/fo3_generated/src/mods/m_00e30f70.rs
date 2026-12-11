pub fn g00e30f70_fn_0(env: &mut Env, fMin: f32, fScaledValue: f32, fValue: f32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_to_i64(((env.x87_div(env.x87_sub((fValue as f64), (fMin as f64)), env.x87_sub((fScaledValue as f64), (fMin as f64))) as f64) * (255.0f64 as f64))) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
