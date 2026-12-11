pub fn g0096ad60_m_root_1(env: &mut Env, this_: u32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return p;
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(p + 12) != PTR_NULL) { 3 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(p + 12);
    p = __t1;
    __pc = 2;
    }
    4 => {
    p = this_;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0096ad60_m_copy_2(env: &mut Env, this_: u32, a: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(a + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(a + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(a + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(a + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0096ad60_m_FUN_0096ad60_0(env: &mut Env, this_: u32, input: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((input + 16) + 12);
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(env.fix::<u32>(input + 36) + 4);
    env.set_fix::<i32>(this_ + 60, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = g0096ad60_m_root_1(env, env.fix::<u32>(input + 36));
    env.set_fix::<u32>(this_ + 56, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(env.fix::<u32>(input + 32) + 4);
    env.set_fix::<i32>(this_ + 52, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = g0096ad60_m_root_1(env, env.fix::<u32>(input + 32));
    env.set_fix::<u32>(this_ + 48, __t5);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if ((!(env.fix::<u32>(this_ + 48) != PTR_NULL)) || ((env.fix::<f32>((input + 16) + 12) as f64) < (env.fix::<f32>((this_ + 32) + 12) as f64))) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}
