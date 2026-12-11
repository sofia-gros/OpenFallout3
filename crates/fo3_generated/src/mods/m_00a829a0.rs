pub fn g00a829a0_m_FUN_00a829a0_0(env: &mut Env, this_: u32, buf: u32, size: i32) -> i32 {
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (n as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = ((env.fix::<i32>(this_ + 12) as i32) + (((env.fix::<i8>(buf + ((i as u32) * 1)) as i32) == (10 as i32)) as i32));
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    6 => {
    n = g00a829a0_vdisp_1(env, env.fix::<u32>(this_ + 8), buf, size);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a829a0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
