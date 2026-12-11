pub fn g005cc130_m_FUN_005cc130_0(env: &mut Env, this_: u32, p: u32) -> u32 {
    let mut total: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_to_i64(((((total as f64) * (19.0f64 as f64)) as f64) / (env.fix::<f32>(this_ + 0) as f64))) as u32);
    __pc = 0;
    }
    2 => {
    return (19 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((total as f64) >= (env.fix::<f32>(this_ + 0) as f64)) { 2 } else { 1 };
    }
    4 => {
    total = (env.x87_add((env.fix::<f32>(p + 0) as f64), (env.fix::<f32>(p + 4) as f64)) as f32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
