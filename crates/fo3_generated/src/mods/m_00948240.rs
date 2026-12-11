pub fn g00948240_m_Derived5130_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_g::<i32>(45, ((env.g::<i32>(45)) + 1));
    __pc = 0;
    }
    2 => {
    let __t1 = env.obj_base(44, 4);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 1;
    }
    3 => {
    env.set_g::<i32>(43, ((env.g::<i32>(43)) + 1));
    __pc = 2;
    }
    4 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = env.obj_base(42, 4);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00948240_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(16);
    g00948240_m_Derived5130_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
