pub fn g00bf9fb0_m_FUN_00bf9fb0_0(env: &mut Env, this_: u32) -> u32 {
    let mut current: u32 = 0;
    let mut previous: u32 = 0;
    let mut data: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return data;
    __pc = 0;
    }
    2 => {
    env.set_fix::<u32>(this_ + 8, ((env.fix::<u32>(this_ + 8)) - 1));
    __pc = 1;
    }
    3 => {
    let _ = ();
    __pc = 2;
    }
    4 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(current + 8, __t1);
    __pc = 3;
    }
    5 => {
    data = env.fix::<u32>(current + 8);
    __pc = 4;
    }
    6 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(previous + 0, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 5;
    }
    8 => {
    __pc = if (previous != PTR_NULL) { 6 } else { 7 };
    }
    9 => {
    let __t4 = previous;
    env.set_fix::<u32>(this_ + 4, __t4);
    __pc = 8;
    }
    10 => {
    previous = env.fix::<u32>(current + 4);
    __pc = 9;
    }
    11 => {
    current = env.fix::<u32>(this_ + 4);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
