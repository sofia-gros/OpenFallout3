pub fn g005c4340_m_FUN_005c4340_0(env: &mut Env, this_: u32, source: u32) -> u32 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(source + 16);
    env.set_fix::<u32>(this_ + 16, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>(source + 12);
    env.set_fix::<f32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>(source + 8);
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(source + 4);
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<f32>(source + 0);
    env.set_fix::<f32>(this_ + 0, __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
