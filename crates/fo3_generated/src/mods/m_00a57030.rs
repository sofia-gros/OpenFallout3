pub fn g00a57030_m_GetKeyTimeRange_0(env: &mut Env, this_: u32, fBeginKeyTime: u32, fEndKeyTime: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(fEndKeyTime, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(fBeginKeyTime, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
