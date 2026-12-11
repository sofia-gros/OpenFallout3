pub fn g00c493a0_m_FUN_00c493a0_0(env: &mut Env, this_: u32, query: u32) -> bool {
    let mut vol: u32 = 0;
    let mut result5: bool = false;
    let mut iNodeIndex: i32 = 0;
    let mut branchTaken: bool = false;
    let mut target: u32 = 0;
    let mut pNext: u32 = 0;
    let mut __pc: u32 = 26;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result5;
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 0) as i32) == (2 as i32));
    result5 = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 0) as i32) != (2 as i32)) && ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 0) as i32) != (3 as i32))) { 16 } else { 2 };
    }
    4 => {
    let __t2 = (if branchTaken { env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 4) } else { env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 8) });
    iNodeIndex = __t2;
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t3 = (!g00c493a0_vdisp_1(env, target, (vol as u32)));
    branchTaken = __t3;
    __pc = 5;
    }
    7 => {
    target = env.fix::<u32>(query + 12);
    __pc = 6;
    }
    8 => {
    let __t4 = (env.fix::<u32>(this_ + 8) + ((env.fix::<i32>(pNext + 0) as u32) * 100));
    vol = __t4;
    __pc = 7;
    }
    9 => {
    pNext = (env.fix::<u32>(this_ + 24) + ((((iNodeIndex as i32) + (1 as i32)) as u32) * 12));
    __pc = 8;
    }
    10 => {
    __pc = 4;
    }
    11 => {
    let __t5 = g00c493a0_vdisp_2(env, target, (vol as u32));
    branchTaken = __t5;
    __pc = 10;
    }
    12 => {
    target = env.fix::<u32>(query + 12);
    __pc = 11;
    }
    13 => {
    let __t6 = (env.fix::<u32>(this_ + 8) + ((env.fix::<i32>(pNext + 0) as u32) * 100));
    vol = __t6;
    __pc = 12;
    }
    14 => {
    pNext = (env.fix::<u32>(this_ + 24) + ((((iNodeIndex as i32) + (1 as i32)) as u32) * 12));
    __pc = 13;
    }
    15 => {
    let __sw: i64 = ((env.fix::<i32>((env.fix::<u32>(this_ + 24) + ((iNodeIndex as u32) * 12)) + 0) as i64) as i64);
    __pc = if __sw == ((7 as i64) as i64) { 14 } else if __sw == ((8 as i64) as i64) { 9 } else { 4 };
    }
    16 => {
    let __t7 = false;
    branchTaken = __t7;
    __pc = 15;
    }
    17 => {
    let __t8 = env.fix::<i32>(this_ + 44);
    iNodeIndex = __t8;
    __pc = 3;
    }
    18 => {
    __pc = if ((env.fix::<i32>(this_ + 40) as i32) > (0 as i32)) { 17 } else { 1 };
    }
    19 => {
    __pc = if result5 { 18 } else { 1 };
    }
    20 => {
    let __t9 = g00c493a0_vdisp_2(env, target, (((this_ + 48) as u32) as u32));
    result5 = __t9;
    __pc = 19;
    }
    21 => {
    target = env.fix::<u32>(query + 12);
    __pc = 20;
    }
    22 => {
    __pc = if (!env.fix::<bool>(this_ + 160)) { 21 } else { 19 };
    }
    23 => {
    __pc = 22;
    }
    24 => {
    __pc = 23;
    }
    25 => {
    result5 = true;
    __pc = 24;
    }
    26 => {
    vol = (0 as u32);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00c493a0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g00c493a0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
