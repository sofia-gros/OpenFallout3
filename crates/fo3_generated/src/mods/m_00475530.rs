pub fn g00475530_m_FUN_00475530_0(env: &mut Env, this_: u32) -> i32 {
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
    __pc = if ((env.fix::<u32>(this_ + 32) != PTR_NULL) && ((env.fix::<f32>(env.fix::<u32>(this_ + 32) + 12) as f64) != (0.0f32 as f64))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
