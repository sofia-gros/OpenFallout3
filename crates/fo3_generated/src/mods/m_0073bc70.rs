pub fn g0073bc70_m_FUN_0073bc70_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.x87_sub((env.g::<f32>(70) as f64), (env.fix::<f32>(this_ + 56) as f64)) > (env.fix::<f32>(this_ + 60) as f64))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
