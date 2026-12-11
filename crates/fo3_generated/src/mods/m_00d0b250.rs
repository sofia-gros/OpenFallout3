pub fn g00d0b250_m_S_00d0b250_RefObj_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i16>(this_ + 6, (1 as i16));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00d0b250_m_FUN_00d0b250_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    g00d0b250_m_S_00d0b250_RefObj_1(env, this_);
    env.set_fix::<f32>(this_ + 8, 33.0f32);
    env.set_fix::<f32>(this_ + 12, 63.0f32);
    break;
    }
    _ => { break; }
    }
    }
}
