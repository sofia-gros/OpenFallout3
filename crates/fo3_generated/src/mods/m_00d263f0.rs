pub fn g00d263f0_m_FUN_00d263f0_0(env: &mut Env, this_: u32, a: i32, b: i32) -> i32 {
    let mut limit: i32 = 0;
    let mut n: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 48;
    __pc = 0;
    }
    2 => {
    let __t1 = n;
    env.set_fix::<i32>(this_ + 28, __t1);
    __pc = 1;
    }
    3 => {
    return ((n as i32) + (36 as i32));
    __pc = 2;
    }
    4 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 28, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 24) == (env.ptr_add((this_ as u32), (36 as i64)) as u32)) { 4 } else { 2 };
    }
    6 => {
    return (-1);
    __pc = 5;
    }
    7 => {
    __pc = if (((n as i32) < (0 as i32)) || ((n as i32) > (limit as i32))) { 6 } else { 5 };
    }
    8 => {
    n = g00d263f0_vdisp_1(env, (env.fix::<u32>(this_ + 24) as u32), a, limit);
    __pc = 7;
    }
    9 => {
    limit = ((b as i32) - (36 as i32));
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00d263f0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
