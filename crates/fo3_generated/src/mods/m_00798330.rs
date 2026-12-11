pub fn g00798330_m_FUN_00798330_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<f32>(this_ + 4) as f64) != (0.0f32 as f64))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
