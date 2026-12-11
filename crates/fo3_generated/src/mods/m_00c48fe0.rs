pub fn g00c48fe0_m_FUN_00c48fe0_0(env: &mut Env, this_: u32) -> i32 {
    let mut iCount: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return iCount;
    __pc = 0;
    }
    2 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 40) as i32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    5 => {
    let __t2 = iCount;
    iCount = ((__t2) + 1);
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<i32>((env.ptr_add((env.fix::<i32>(this_ + 24) as u32), (((i as i32) * (12 as i32)) as i64)) as u32)) as i32) == (7 as i32)) || ((env.fix::<i32>((env.ptr_add((env.fix::<i32>(this_ + 24) as u32), (((i as i32) * (12 as i32)) as i64)) as u32)) as i32) == (8 as i32))) { 5 } else { 2 };
    }
    7 => {
    i = 0;
    __pc = 3;
    }
    8 => {
    iCount = 0;
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
