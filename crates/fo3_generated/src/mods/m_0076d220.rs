pub fn g0076d220_m_FUN_0076d220_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 1580, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 1576, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(this_ + 1576) != 0) && ((env.fix::<f32>(this_ + 1580) as f64) > (5.0f32 as f64))) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
