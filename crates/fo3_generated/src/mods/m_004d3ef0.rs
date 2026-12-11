pub fn g004d3ef0_m_FUN_004d3ef0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 207, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 200, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (1 as u8);
    env.set_fix::<u8>(this_ + 206, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if (!(env.fix::<u8>(this_ + 206) != 0)) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}
