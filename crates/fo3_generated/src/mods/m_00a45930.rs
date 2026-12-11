pub fn g00a45930_m_FUN_00a45930_0(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(v + 12);
    env.set_fix::<f32>(this_ + 44, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(v + 8);
    env.set_fix::<f32>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(v + 0);
    env.set_fix::<f32>(this_ + 32, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
