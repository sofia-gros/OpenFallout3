pub fn g0076dc20_m_FUN_0076dc20_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 5.0f32;
    env.set_fix::<f32>(this_ + 488, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<f32>(this_ + 488) as f64) == (-(1.0f32 as f64))) { 1 } else { 0 };
    }
    3 => {
    env.set_fix::<i32>(this_ + 484, ((env.fix::<i32>(this_ + 484)) + 1));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
