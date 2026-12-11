pub fn g0073b820_m_FUN_0073b820_0(env: &mut Env, this_: u32, a: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(((this_ + 836) as u32)) as f64), (a as f64)) as f32);
    env.set_fix::<f32>(((this_ + 836) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
