pub fn g00e11960_m_FUN_00e11960_0(env: &mut Env, this_: u32) -> i32 {
    let mut iMaxValue: i32 = 0;
    let mut p: u32 = 0;
    let mut v: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((iMaxValue as i32) + (1 as i32));
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 6 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(((p as u32) as u32));
    p = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = v;
    iMaxValue = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((v as i32) > (iMaxValue as i32)) { 4 } else { 3 };
    }
    6 => {
    v = env.fix::<i32>((env.ptr_add((p as u32), (48 as i64)) as u32));
    __pc = 5;
    }
    7 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 2;
    }
    8 => {
    iMaxValue = (-1);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
