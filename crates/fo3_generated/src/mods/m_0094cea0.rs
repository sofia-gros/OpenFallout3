pub fn g0094cea0_m_Constraint_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.g::<i32>(47) as i32) + (1 as i32));
    env.set_g::<i32>(47, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.obj_base(46, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.g::<u32>(43) as u32) + (1 as u32));
    env.set_g::<u32>(43, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.obj_base(40, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g0094cea0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(16);
    g0094cea0_m_Constraint_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
