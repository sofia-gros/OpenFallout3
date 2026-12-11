pub fn g00954ff0_m_FUN_00954ff0_0(env: &mut Env, this_: u32, result: u32) -> u32 {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let mut v: u32 = 0;
    let mut __pc: u32 = 25;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 3;
    }
    2 => {
    return result;
    __pc = 0;
    }
    3 => {
    let __t1 = false;
    env.set_fix::<bool>(result, __t1);
    __pc = 2;
    }
    4 => {
    return result;
    __pc = 1;
    }
    5 => {
    let __t2 = true;
    env.set_fix::<bool>(result, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 7;
    }
    7 => {
    __pc = if ((i as i32) < (count as i32)) { 9 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if ((((env.fix::<u32>(env.fix::<u32>(this_ + 28) + ((i as u32) * 4)) as u32) & (2 as u32)) as u32) != (0 as u32)) { 8 } else { 6 };
    }
    10 => {
    let __t4 = 0;
    i = __t4;
    __pc = 7;
    }
    11 => {
    __pc = if env.fix::<bool>(this_ + 40) { 10 } else { 5 };
    }
    12 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 13;
    }
    13 => {
    __pc = if ((i as i32) < (count as i32)) { 15 } else { 11 };
    }
    14 => {
    __pc = 1;
    }
    15 => {
    __pc = if ((((env.fix::<u32>(env.fix::<u32>(this_ + 28) + ((i as u32) * 4)) as u32) & (1 as u32)) as u32) != (0 as u32)) { 14 } else { 12 };
    }
    16 => {
    let __t6 = 0;
    i = __t6;
    __pc = 13;
    }
    17 => {
    __pc = if env.fix::<bool>(this_ + 41) { 16 } else { 11 };
    }
    18 => {
    let __t7 = i;
    i = ((__t7) + 1);
    __pc = 19;
    }
    19 => {
    __pc = if ((i as i32) < (count as i32)) { 22 } else { 17 };
    }
    20 => {
    __pc = 1;
    }
    21 => {
    __pc = if (((((v as u32) & (1 as u32)) as u32) != (0 as u32)) && ((((v as u32) & (2 as u32)) as u32) != (0 as u32))) { 20 } else { 18 };
    }
    22 => {
    v = env.fix::<u32>(env.fix::<u32>(this_ + 28) + ((i as u32) * 4));
    __pc = 21;
    }
    23 => {
    let __t8 = 0;
    i = __t8;
    __pc = 19;
    }
    24 => {
    __pc = 23;
    }
    25 => {
    count = env.fix::<i32>(env.fix::<u32>(this_ + 0) + 16);
    __pc = 24;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
