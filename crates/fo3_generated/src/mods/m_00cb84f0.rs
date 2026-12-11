pub fn g00cb84f0_m_S00cb84f0_Obj_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(133, 4) as u32);
    env.set_fix::<u32>((this_ as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.g::<i32>(15) as i32) + (1 as i32));
    env.set_g::<i32>(15, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.obj_base(18, 4) as u32);
    env.set_fix::<u32>((this_ as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((env.g::<i32>(16) as i32) + (1 as i32));
    env.set_g::<i32>(16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.obj_base(19, 4) as u32);
    env.set_fix::<u32>((this_ as u32), __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00cb84f0_fn_0(env: &mut Env) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (p as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t1: u32 = env.alloc(16);
    g00cb84f0_m_S00cb84f0_Obj_1(env, __t1);
    p = __t1;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
