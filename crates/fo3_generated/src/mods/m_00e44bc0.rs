pub fn g00e44bc0_m_TriggerIfElapsed_0(env: &mut Env, this_: u32, a: i32, b: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(this_ + 36);
    env.set_fix::<f32>(this_ + 40, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (!((env.fix::<f32>(this_ + 40) as f64) > (0.0f32 as f64))) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00e44bc0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
