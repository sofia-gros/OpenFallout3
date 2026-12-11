pub fn g004776e0_m_FUN_004776e0_0(env: &mut Env, this_: u32, result: u32, value: u32, values: u32) -> () {
    let mut table: u32 = 0;
    let mut found: i32 = 0;
    let mut index: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(result, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((index as u32) < (env.fix::<u32>(this_ + 4) as u32)) { 8 } else { 1 };
    }
    3 => {
    current = env.ptr_add(current, 4);
    __pc = 2;
    }
    4 => {
    index = ((index) + 1);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t2 = (found as u32);
    env.set_fix::<u32>(result, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if ((found as i32) != (0 as i32)) { 6 } else { 4 };
    }
    8 => {
    let __t3 = env.fix::<i32>(current);
    found = __t3;
    __pc = 7;
    }
    9 => {
    current = env.ptr_add(env.fix::<u32>(this_ + 8), (((index as i64)) * 4));
    __pc = 8;
    }
    10 => {
    __pc = if ((index as u32) < (env.fix::<u32>(this_ + 4) as u32)) { 9 } else { 1 };
    }
    11 => {
    index = (((g004776e0_vdisp_1(env, this_, env.fix::<i32>(table + ((1 as u32) * 4))) as u32) as u32) + (1 as u32));
    __pc = 10;
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    let __t4 = (found as u32);
    env.set_fix::<u32>(result, __t4);
    __pc = 12;
    }
    14 => {
    __pc = if ((found as i32) != (0 as i32)) { 13 } else { 11 };
    }
    15 => {
    found = env.fix::<i32>(table + ((0 as u32) * 4));
    __pc = 14;
    }
    16 => {
    let __t5 = env.fix::<i32>(table + ((4 as u32) * 4));
    env.set_fix::<i32>((values + ((2 as u32) * 4)), __t5);
    __pc = 15;
    }
    17 => {
    let __t6 = env.fix::<i32>(table + ((3 as u32) * 4));
    env.set_fix::<i32>((values + ((1 as u32) * 4)), __t6);
    __pc = 16;
    }
    18 => {
    let __t7 = env.fix::<i32>(table + ((2 as u32) * 4));
    env.set_fix::<i32>(values, __t7);
    __pc = 17;
    }
    19 => {
    let __t8 = env.fix::<i32>(table + ((1 as u32) * 4));
    env.set_fix::<i32>(value, __t8);
    __pc = 18;
    }
    20 => {
    table = env.fix::<u32>(result);
    __pc = 19;
    }
    _ => { break; }
    }
    }
}

pub fn g004776e0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
