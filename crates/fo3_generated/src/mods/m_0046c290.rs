pub fn g0046c290_m_FUN_0046c290_0(env: &mut Env, this_: u32, v: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((((!((env.fix::<f32>(v + ((0 as u32) * 4)) as f64) < (-(env.fix::<f32>(this_ + 24) as f64)))) && (!((env.fix::<f32>(v + ((1 as u32) * 4)) as f64) < (-(env.fix::<f32>(this_ + 28) as f64))))) && (!((env.fix::<f32>(v + ((2 as u32) * 4)) as f64) < (-(env.fix::<f32>(this_ + 32) as f64))))) && (!((env.fix::<f32>(v + ((0 as u32) * 4)) as f64) > (env.fix::<f32>(this_ + 24) as f64)))) && (!((env.fix::<f32>(v + ((1 as u32) * 4)) as f64) > (env.fix::<f32>(this_ + 28) as f64)))) && (!((env.fix::<f32>(v + ((2 as u32) * 4)) as f64) > (env.fix::<f32>(this_ + 32) as f64))))) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
