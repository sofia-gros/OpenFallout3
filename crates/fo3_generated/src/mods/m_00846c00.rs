pub fn g00846c00_m_SpawnedPixelData_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u32);
    env.set_fix::<u32>(this_ + 104, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 100, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 108, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 96, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 92, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>(this_ + 88, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>(this_ + 84, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (0 as u32);
    env.set_fix::<u32>(this_ + 80, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (0 as u32);
    env.set_fix::<u32>(this_ + 76, __t9);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}

pub fn g00846c00_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(116);
    g00846c00_m_SpawnedPixelData_1(env, __t1);
    return (__t1 as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
