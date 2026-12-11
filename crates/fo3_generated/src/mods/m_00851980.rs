pub fn g00851980_m_Sum_1(env: &mut Env, this_: u32, n: u32) -> () {
    let mut u4: i32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(n + 12) as i32) + (u4 as i32));
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    u4 = env.fix::<i32>((this_ + 4));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00851980_m_FinalizeEntries_0(env: &mut Env, this_: u32) -> () {
    let mut last: u32 = 0;
    let mut i: i32 = 0;
    let mut e: u32 = 0;
    let mut a: u8 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 204, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) - 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) >= (0 as i32)) { 15 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<i32>((env.fix::<u32>(this_ + 196) + ((((i as i32) + (1 as i32)) as u32) * 20)) + 0);
    env.set_fix::<i32>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 0, __t2);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i32>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 4) as i32) == (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    let __t3 = (1 as u8);
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 16, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = (0 as u8);
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((((i as i32) + (1 as i32)) as u32) * 20)) + 16, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = env.fix::<i32>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 4);
    env.set_fix::<i32>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 12, __t5);
    __pc = 2;
    }
    10 => {
    let __t6 = a;
    env.set_fix::<u8>(e + 16, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = (0 as u8);
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 16, __t7);
    __pc = 2;
    }
    12 => {
    __pc = if ((env.fix::<i32>(e + 4) as i32) != (0 as i32)) { 10 } else { 11 };
    }
    13 => {
    __pc = if ((((a as i32) != (0 as i32)) && ((env.fix::<u8>((env.fix::<u32>(this_ + 196) + ((((i as i32) + (1 as i32)) as u32) * 20)) + 16) as i32) != (0 as i32))) || (((env.fix::<i32>(e + 4) as i32) == (0 as i32)) && ((env.fix::<u8>((env.fix::<u32>(this_ + 196) + ((((i as i32) + (1 as i32)) as u32) * 20)) + 16) as i32) != (0 as i32)))) { 8 } else { 12 };
    }
    14 => {
    a = env.fix::<u8>((env.fix::<u32>(this_ + 196) + ((i as u32) * 20)) + 8);
    __pc = 13;
    }
    15 => {
    e = (env.fix::<u32>(this_ + 196) + ((i as u32) * 20));
    __pc = 14;
    }
    16 => {
    i = ((env.fix::<i32>(this_ + 200) as i32) - (2 as i32));
    __pc = 3;
    }
    17 => {
    let __t8 = (0 as u8);
    env.set_fix::<u8>(last + 16, __t8);
    __pc = 16;
    }
    18 => {
    let __t9 = env.fix::<u8>(last + 8);
    env.set_fix::<u8>(last + 16, __t9);
    __pc = 16;
    }
    19 => {
    let __t10 = env.fix::<i32>(last + 4);
    env.set_fix::<i32>(last + 12, __t10);
    __pc = 18;
    }
    20 => {
    __pc = if ((env.fix::<i32>(last + 4) as i32) == (0 as i32)) { 17 } else { 19 };
    }
    21 => {
    last = (env.fix::<u32>(this_ + 196) + ((((env.fix::<i32>(this_ + 200) as i32) - (1 as i32)) as u32) * 20));
    __pc = 20;
    }
    22 => {
    return;
    __pc = 21;
    }
    23 => {
    __pc = if ((env.fix::<u8>(this_ + 204) as i32) == (0 as i32)) { 22 } else { 21 };
    }
    _ => { break; }
    }
    }
}
