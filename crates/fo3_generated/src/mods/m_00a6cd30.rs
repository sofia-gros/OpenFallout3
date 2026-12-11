pub fn g00a6cd30_m_ResetTiming_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(5);
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((env.fix::<u16>(this_ + 8) as i32) & (1 as i32)) != 0) { 1 } else { 0 };
    }
    3 => {
    let __t2 = env.g::<f32>(5);
    env.set_fix::<f32>(this_ + 32, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (((env.fix::<u16>(this_ + 8) as i32) & (65527 as i32)) as u16);
    env.set_fix::<u16>(this_ + 8, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
