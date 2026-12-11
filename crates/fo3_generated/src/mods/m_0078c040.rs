pub fn g0078c040_m_FUN_0078c040_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>(this_ + 340) as f64) - (env.g::<f64>(58) as f64)) as f32);
    env.set_fix::<f32>(this_ + 340, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
