pub fn g00954f90_m_FUN_00954f90_0(env: &mut Env, this_: u32) -> u32 {
    let mut iCount: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 4);
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    env.set_fix::<bool>(this_ + 41, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = false;
    env.set_fix::<bool>(this_ + 40, __t2);
    __pc = 2;
    }
    4 => {
    i = ((i) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) < (iCount as i32)) { 6 } else { 3 };
    }
    6 => {
    let __t3 = 2;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 4)), __t3);
    __pc = 4;
    }
    7 => {
    i = 0;
    __pc = 5;
    }
    8 => {
    iCount = env.fix::<i32>(env.fix::<u32>(this_ + 0) + 16);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
