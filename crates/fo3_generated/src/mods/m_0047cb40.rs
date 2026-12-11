pub fn g0047cb40_m_FUN_0047cb40_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(this_ + 272, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.g::<f32>(35);
    env.set_fix::<f32>(this_ + 272, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (!((value as f64) < (env.g::<f64>(34) as f64))) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
