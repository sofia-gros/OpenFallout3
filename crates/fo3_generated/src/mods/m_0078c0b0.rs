pub fn g0078c0b0_m_FUN_0078c0b0_0(env: &mut Env, this_: u32) -> i32 {
    let mut n: i32 = 0;
    let mut i: u32 = 0;
    let mut a: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return n;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 36) as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = n;
    n = ((__t1) + 1);
    __pc = 2;
    }
    5 => {
    __pc = if ((a != PTR_NULL) && g0078c0b0_vdisp_1(env, a)) { 4 } else { 2 };
    }
    6 => {
    a = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    i = env.fix::<u32>(this_ + 20);
    __pc = 3;
    }
    8 => {
    n = 0;
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0078c0b0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
