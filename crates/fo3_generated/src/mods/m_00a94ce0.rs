pub fn g00a94ce0_m_FUN_00a94ce0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 268, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 264, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 1.0f32;
    env.set_fix::<f32>(this_ + 272, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (4 as u8);
    env.set_fix::<u8>(this_ + 157, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
