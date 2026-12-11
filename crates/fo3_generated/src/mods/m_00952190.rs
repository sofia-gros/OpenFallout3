pub fn g00952190_m_Data_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i32>(this_ + 0, 0);
    env.set_fix::<f32>(this_ + 4, env.g::<f32>(18));
    env.set_fix::<i32>(this_ + 8, 0);
    env.set_fix::<f32>(this_ + 12, env.g::<f32>(16));
    env.set_fix::<f32>(this_ + 16, env.g::<f32>(65));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00952190_m_FUN_00952190_0(env: &mut Env, this_: u32, created: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 12);
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    env.set_fix::<bool>(created, __t1);
    __pc = 1;
    }
    3 => {
    let __t2: u32 = env.alloc(180);
    g00952190_m_Data_1(env, __t2);
    let __t3 = __t2;
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = false;
    env.set_fix::<bool>(created, __t4);
    __pc = 1;
    }
    5 => {
    __pc = if (!(env.fix::<u32>(this_ + 12) != PTR_NULL)) { 3 } else { 4 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
