pub fn g00948c60_m_CC5930_Obj_1(env: &mut Env, this_: u32) -> () {
    let mut count: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.g::<i32>(114) as u32) + (count as u32)) as i32);
    env.set_g::<i32>(114, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.obj_base(115, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.g::<i32>(43) as u32) + (count as u32)) as i32);
    env.set_g::<i32>(43, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.obj_base(42, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 4;
    }
    6 => {
    count = (1 as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00948c60_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(16);
    g00948c60_m_CC5930_Obj_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
