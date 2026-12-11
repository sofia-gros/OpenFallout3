pub fn g00a348a0_m_FUN_00a348a0_0(env: &mut Env, this_: u32, arg0: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(17);
    env.set_fix::<f32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 44, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 40, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>(this_ + 36, __t4);
    let __t5 = __t4;
    env.set_fix::<f32>(this_ + 32, __t5);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
