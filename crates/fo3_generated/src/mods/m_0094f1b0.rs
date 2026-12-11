pub fn g0094f1b0_m_BD70_Object_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_g::<i32>(62, ((env.g::<i32>(62)) + 1));
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.obj_base(61, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    env.set_g::<i32>(63, ((env.g::<i32>(63)) + 1));
    __pc = 3;
    }
    5 => {
    let __t3 = (env.obj_base(60, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 4;
    }
    6 => {
    env.set_g::<u32>(18, ((env.g::<u32>(18)) + 1));
    __pc = 5;
    }
    7 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 16, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 12, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = (env.obj_base(22, 0) as u32);
    env.set_fix::<u32>(this_ + 0, __t6);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g0094f1b0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(24);
    g0094f1b0_m_BD70_Object_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
