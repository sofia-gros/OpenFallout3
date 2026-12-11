pub fn g00e368d0_m_SetTargetArg_0(env: &mut Env, this_: u32, arg: u32) -> () {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let mut t: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (count as i32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = arg;
    env.set_fix::<u32>(t + 44, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (t != 0) { 3 } else { 1 };
    }
    5 => {
    t = env.fix::<u32>((env.fix::<u32>(this_ + 16) + ((i as u32) * 96)) + 0);
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    7 => {
    let __t3 = arg;
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 6;
    }
    8 => {
    count = env.fix::<i32>(this_ + 20);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
