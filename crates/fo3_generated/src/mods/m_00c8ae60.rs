pub fn g00c8ae60_m_Object_00c8ae60_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_g::<i32>(56, ((env.g::<i32>(56)) + 1));
    __pc = 0;
    }
    2 => {
    let __t1 = env.obj_base(83, 4);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 1;
    }
    3 => {
    env.set_g::<i32>(84, ((env.g::<i32>(84)) + 1));
    __pc = 2;
    }
    4 => {
    let __t2 = env.obj_base(82, 4);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 3;
    }
    5 => {
    env.set_g::<i32>(28, ((env.g::<i32>(28)) + 1));
    __pc = 4;
    }
    6 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 16, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 12, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = env.obj_base(26, 4);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00c8ae60_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(20);
    g00c8ae60_m_Object_00c8ae60_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
