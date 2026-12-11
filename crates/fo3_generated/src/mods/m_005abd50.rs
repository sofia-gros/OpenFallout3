pub fn g005abd50_m_FUN_005abd50_0(env: &mut Env, this_: u32) -> () {
    let mut v: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (v != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    v = env.fix::<u32>(this_ + 4);
    __pc = 2;
    }
    4 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 0, __t2);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g005abd50_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
