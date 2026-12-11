pub fn g00a3f990_m_FUN_00a3f990_0(env: &mut Env, this_: u32, puiValue: u32, piValue: u32, pucValue: u32) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(pucValue, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(piValue, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(puiValue, __t3);
    __pc = 3;
    }
    5 => {
    return env.fix::<i32>((env.ptr_add((p as u32), (36 as i64)) as u32));
    __pc = 4;
    }
    6 => {
    let __t4 = env.fix::<u8>((env.ptr_add((p as u32), (29 as i64)) as u32));
    env.set_fix::<u8>(pucValue, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<i32>((env.ptr_add((p as u32), (20 as i64)) as u32));
    env.set_fix::<i32>(piValue, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (env.fix::<u16>((env.ptr_add((p as u32), (10 as i64)) as u32)) as u32);
    env.set_fix::<u32>(puiValue, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if (p != PTR_NULL) { 8 } else { 4 };
    }
    10 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
