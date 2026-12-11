pub fn g00a546b0_m_FUN_00a546b0_0(env: &mut Env, this_: u32, s: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i8>(s + 36);
    env.set_fix::<i8>(this_ + 100, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(s + 32);
    env.set_fix::<i32>(this_ + 96, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(s + 28);
    env.set_fix::<f32>(this_ + 92, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(s + 24);
    env.set_fix::<f32>(this_ + 88, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(s + 20);
    env.set_fix::<f32>(this_ + 84, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(s + 16);
    env.set_fix::<f32>(this_ + 80, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(s + 8);
    env.set_fix::<f32>(this_ + 72, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(s + 4);
    env.set_fix::<f32>(this_ + 68, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(s + 0);
    env.set_fix::<f32>(this_ + 64, __t9);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
