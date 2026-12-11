pub fn g0072c500_m_FUN_0072c500_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(this_ + 752) as f64), (env.g::<f32>(73) as f64)) as f32);
    env.set_fix::<f32>(this_ + 752, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
