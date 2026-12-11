pub fn g0094d600_m_ShapeC_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_g::<i32>(52, ((env.g::<i32>(52)) + 1));
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g0094d600_m_FUN_0094d600_0(env: &mut Env, this_: u32, arg: i32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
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
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t1: u32 = env.alloc(20);
    g0094d600_m_ShapeC_2(env, __t1);
    p = __t1;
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

pub fn g0094d600_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
