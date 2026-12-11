pub fn g00cb79d0_m_S_00cb79d0_C_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<i32>(106);
    env.set_g::<i32>(106, ((__t1) + 1));
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00cb79d0_m_FUN_00921c10_0(env: &mut Env, this_: u32, arg: i32) -> u32 {
    let mut obj: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return obj;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t1: u32 = env.alloc(20);
    g00cb79d0_m_S_00cb79d0_C_2(env, __t1);
    obj = __t1;
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00cb79d0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
