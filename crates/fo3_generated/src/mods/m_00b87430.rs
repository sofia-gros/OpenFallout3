pub fn g00b87430_m_IsAlphaVisible_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return ((env.fix::<f32>(this_ + 88) as f64) > (0.0f32 as f64));
    __pc = 1;
    }
    3 => {
    __pc = if (((env.g::<i32>(49) as i32) > (4 as i32)) && env.g::<bool>(50)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
