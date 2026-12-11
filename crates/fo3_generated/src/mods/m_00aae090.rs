pub fn g00aae090_m_FUN_00aae090_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut value: i32 = 0;
    let mut mid: u32 = 0;
    let mut leaf: u32 = 0;
    let mut second: u32 = 0;
    let mut value2: i32 = 0;
    let mut mid2: u32 = 0;
    let mut leaf2: u32 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((result as i32) | (((value2 as i32) == (1 as i32)) as i32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(leaf2 + 8);
    value2 = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    value2 = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if (leaf2 != 0) { 3 } else { 4 };
    }
    6 => {
    leaf2 = env.fix::<u32>(mid2 + 12);
    __pc = 5;
    }
    7 => {
    let __t4 = 0;
    value2 = __t4;
    __pc = 2;
    }
    8 => {
    __pc = if (mid2 != 0) { 6 } else { 7 };
    }
    9 => {
    mid2 = env.fix::<u32>(second + 172);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = if (second != 0) { 10 } else { 1 };
    }
    12 => {
    second = env.fix::<u32>(this_ + 256);
    __pc = 11;
    }
    13 => {
    let __t5 = ((((value as i32) == (1 as i32))) as i32);
    result = __t5;
    __pc = 12;
    }
    14 => {
    let __t6 = env.fix::<i32>(leaf + 8);
    value = __t6;
    __pc = 13;
    }
    15 => {
    let __t7 = 0;
    value = __t7;
    __pc = 13;
    }
    16 => {
    __pc = if (leaf != 0) { 14 } else { 15 };
    }
    17 => {
    leaf = env.fix::<u32>(mid + 12);
    __pc = 16;
    }
    18 => {
    let __t8 = 0;
    value = __t8;
    __pc = 13;
    }
    19 => {
    __pc = if (mid != 0) { 17 } else { 18 };
    }
    20 => {
    mid = env.fix::<u32>(env.fix::<u32>(this_ + 252) + 172);
    __pc = 19;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    __pc = if (env.fix::<u32>(this_ + 252) != 0) { 21 } else { 12 };
    }
    23 => {
    result = 0;
    __pc = 22;
    }
    _ => { break; }
    }
    }
    return 0;
}
