pub fn g00a45a40_m_GetSomeData_0(env: &mut Env, this_: u32, piFirst: u32, piSecond: u32, c: u32) -> i32 {
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(q + ((1 as u32) * 4));
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i8>(env.ptr_add((q as u32), (53 as i64)));
    env.set_fix::<i8>(c, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(q + ((2 as u32) * 4));
    env.set_fix::<i32>(piSecond, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(q + ((0 as u32) * 4));
    env.set_fix::<i32>(piFirst, __t3);
    __pc = 3;
    }
    5 => {
    q = (env.ptr_add((p as u32), (20 as i64)) as u32);
    __pc = 4;
    }
    6 => {
    return 0;
    __pc = 0;
    }
    7 => {
    let __t4 = (0 as i8);
    env.set_fix::<i8>(c, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = 0;
    env.set_fix::<i32>(piSecond, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = 0;
    env.set_fix::<i32>(piFirst, __t6);
    __pc = 8;
    }
    10 => {
    __pc = if (p != PTR_NULL) { 5 } else { 9 };
    }
    11 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (72 as i64)) as u32));
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
