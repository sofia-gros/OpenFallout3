pub fn g00a45a90_m_GetSomeValues_0(env: &mut Env, this_: u32, piValue1: u32, piValue2: u32, c: u32) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.ptr_add((p as u32), (36 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i8>(env.ptr_add((p as u32), (74 as i64)));
    env.set_fix::<i8>(c, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>((env.ptr_add((p as u32), (40 as i64)) as u32));
    env.set_fix::<i32>(piValue2, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>((env.ptr_add((p as u32), (32 as i64)) as u32));
    env.set_fix::<i32>(piValue1, __t3);
    __pc = 3;
    }
    5 => {
    return 0;
    __pc = 0;
    }
    6 => {
    let __t4 = (0 as i8);
    env.set_fix::<i8>(c, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = 0;
    env.set_fix::<i32>(piValue2, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = 0;
    env.set_fix::<i32>(piValue1, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if (p != PTR_NULL) { 4 } else { 8 };
    }
    10 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (72 as i64)) as u32));
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
