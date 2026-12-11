pub fn g00727020_m_FUN_00723640_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 7;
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
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (-1);
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 4, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 0, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = env.g::<f32>(322);
    env.set_fix::<f32>(this_ + 16, __t6);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00727020_m_FUN_00727020_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 4;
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
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 44, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t2 = (env.obj_base(84, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
