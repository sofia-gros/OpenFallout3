pub fn g0046c0c0_m_FUN_0046c0c0_0(env: &mut Env, this_: u32, source: u32) -> u32 {
    let mut value: f32 = 0.0;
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
    let __t1 = value;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(source + 8);
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(source + 4);
    env.set_fix::<i32>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<i32>(source + 0);
    env.set_fix::<i32>(this_ + 0, __t4);
    __pc = 4;
    }
    6 => {
    value = env.fix::<f32>(source + 12);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
