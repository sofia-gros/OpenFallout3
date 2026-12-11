pub fn g00baeba0_fn_0(env: &mut Env, color: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((env.x87_to_i64(((env.fix::<f32>(color + 0) as f64) * (255.0f64 as f64))) as u32) as u32) + ((((env.x87_to_i64(((env.fix::<f32>(color + 4) as f64) * (255.0f64 as f64))) as u32) as u32) << ((8) as u32)) as u32)) as u32) + ((((env.x87_to_i64(((env.fix::<f32>(color + 8) as f64) * (255.0f64 as f64))) as u32) as u32) << ((16) as u32)) as u32)) as u32) - (16777216 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
