pub fn g00a45ae0_m_GetSomePtrValues_0(env: &mut Env, this_: u32, piValue1: u32, piValue2: u32, c: u32) -> i32 {
    let mut p: u32 = 0;
    let mut pc: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.ptr_add(pc, (48 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i8>(pc + ((75 as u32) * 1));
    env.set_fix::<i8>(c, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>((env.ptr_add(pc, (52 as i64)) as u32));
    env.set_fix::<i32>(piValue2, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>((env.ptr_add(pc, (44 as i64)) as u32));
    env.set_fix::<i32>(piValue1, __t3);
    __pc = 3;
    }
    5 => {
    pc = (p as u32);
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
    env.set_fix::<i32>(piValue2, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = 0;
    env.set_fix::<i32>(piValue1, __t6);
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
