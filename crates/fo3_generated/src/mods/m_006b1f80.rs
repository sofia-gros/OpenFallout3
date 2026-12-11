pub fn g006b1f80_m_FUN_006b1f80_0(env: &mut Env, this_: u32, f: bool, d: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = f;
    env.set_fix::<bool>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = d;
    env.set_fix::<f32>(this_ + 20, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
