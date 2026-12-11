pub fn g00a97840_m_FUN_00a97840_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut v: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(v + 12);
    env.set_fix::<f32>(out + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(v + 8);
    env.set_fix::<f32>(out + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>(out + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(v + 0);
    env.set_fix::<f32>(out + 0, __t4);
    __pc = 3;
    }
    5 => {
    v = env.fix::<u32>(this_ + 24);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
