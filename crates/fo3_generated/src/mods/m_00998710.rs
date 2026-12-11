pub fn g00998710_fn_0(env: &mut Env, apFirst: u32, apSecond: u32) -> u32 {
    let mut pSmaller: u32 = 0;
    let mut pOther: u32 = 0;
    let mut iEntryCount: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (iEntryCount as i32)) { 5 } else { 1 };
    }
    4 => {
    return env.fix::<u32>(((env.fix::<i32>(pSmaller + 76) as u32) + ((i as u32) * 8)) + 0);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(((env.fix::<i32>(pSmaller + 76) as u32) + ((i as u32) * 8)) + 4) == pOther) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    7 => {
    iEntryCount = (env.fix::<u32>(pSmaller + 80) as i32);
    __pc = 6;
    }
    8 => {
    let __t2 = apSecond;
    pOther = __t2;
    __pc = 7;
    }
    9 => {
    let __t3 = apFirst;
    pSmaller = __t3;
    __pc = 8;
    }
    10 => {
    let __t4 = apFirst;
    pOther = __t4;
    __pc = 7;
    }
    11 => {
    let __t5 = apSecond;
    pSmaller = __t5;
    __pc = 10;
    }
    12 => {
    __pc = if (((env.fix::<u32>(apFirst + 80) as i32) as i32) <= ((env.fix::<u32>(apSecond + 80) as i32) as i32)) { 9 } else { 11 };
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
