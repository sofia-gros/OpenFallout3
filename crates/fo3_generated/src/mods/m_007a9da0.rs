pub fn g007a9da0_m_Find_1(env: &mut Env, this_: u32, v: u32) -> i32 {
    let mut i: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 8) as u32)) { 5 } else { 1 };
    }
    4 => {
    return (i as i32);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u32>(this_ + 4) != PTR_NULL) && (env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4)) == v)) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g007a9da0_m_FUN_007a9da0_0(env: &mut Env, this_: u32, v: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(4);
    env.set_fix::<u32>(__t1, (v as u32));
    return ((g007a9da0_m_Find_1(env, this_, __t1) as i32) != ((-1) as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
