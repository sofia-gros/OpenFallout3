pub fn g00b719e0_m_ComputeWeightedSum_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((env.fix::<f32>(this_ + 4) as f64) * (env.g::<f64>(11) as f64)) as f64) + (((env.fix::<f32>(this_ + 0) as f64) * (env.g::<f64>(10) as f64)) as f64)) as f64) + (((env.fix::<f32>(this_ + 8) as f64) * (env.g::<f64>(9) as f64)) as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
