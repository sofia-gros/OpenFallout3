pub fn g008ea1d0_m_FUN_008ea1d0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 904) as f64), (env.fix::<f32>(this_ + 980) as f64)) as f32);
    env.set_fix::<f32>(this_ + 980, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
