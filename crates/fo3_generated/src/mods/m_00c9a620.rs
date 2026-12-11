pub fn g00c9a620_m_FUN_00c9a620_0(env: &mut Env, this_: u32, other: u32) -> i32 {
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
    __pc = if ((((env.fix::<f32>(this_ + 0) as f64) == (env.fix::<f32>(other + ((0 as u32) * 4)) as f64)) && ((env.fix::<f32>(this_ + 4) as f64) == (env.fix::<f32>(other + ((1 as u32) * 4)) as f64))) && ((env.fix::<f32>(this_ + 8) as f64) == (env.fix::<f32>(other + ((2 as u32) * 4)) as f64))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
