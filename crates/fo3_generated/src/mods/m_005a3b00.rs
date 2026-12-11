pub fn g005a3b00_m_FUN_005a3b00_0(env: &mut Env, this_: u32) -> f32 {
    let mut v2: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((v2 as f64)).sqrt() as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((((((env.fix::<f32>(this_ + 4) as f64) as f64) * (env.fix::<f32>(this_ + 4) as f64)) as f64) + ((((env.fix::<f32>(this_ + 0) as f64) as f64) * (env.fix::<f32>(this_ + 0) as f64)) as f64)) as f32);
    v2 = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
