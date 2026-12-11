pub fn g00798440_m_FUN_00798440_0(env: &mut Env, this_: u32) -> i32 {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((d as f64) >= (env.g::<f32>(75) as f64))) as i32);
    __pc = 0;
    }
    2 => {
    d = (env.x87_sub((env.g::<f32>(25) as f64), (env.fix::<f32>(this_ + 140) as f64)) as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
