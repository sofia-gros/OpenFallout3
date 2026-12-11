pub fn g00e32d90_fn_0(env: &mut Env, aiLowIndex: i32, aiHighIndex: i32, key: u8, aucTable: u32) -> i32 {
    let mut hi: i32 = 0;
    let mut lo: i32 = 0;
    let mut mid: i32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 2;
    }
    2 => {
    __pc = if true { 8 } else { 0 };
    }
    3 => {
    let __t1 = ((((lo as i32) + (hi as i32)) as i32) / (2 as i32));
    mid = __t1;
    __pc = 1;
    }
    4 => {
    let __t2 = mid;
    lo = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = mid;
    hi = __t3;
    __pc = 3;
    }
    6 => {
    __pc = if ((key as u8) < (env.fix::<u8>(aucTable + ((mid as u32) * 1)) as u8)) { 4 } else { 5 };
    }
    7 => {
    return mid;
    __pc = 6;
    }
    8 => {
    __pc = if (((env.fix::<u8>(aucTable + ((mid as u32) * 1)) as u8) <= (key as u8)) && ((key as u8) < (env.fix::<u8>(aucTable + ((((mid as i32) + (1 as i32)) as u32) * 1)) as u8))) { 7 } else { 6 };
    }
    9 => {
    mid = ((((lo as i32) + (hi as i32)) as i32) / (2 as i32));
    __pc = 2;
    }
    10 => {
    lo = ((aiLowIndex as i32) + (1 as i32));
    __pc = 9;
    }
    11 => {
    hi = aiHighIndex;
    __pc = 10;
    }
    12 => {
    return aiHighIndex;
    __pc = 11;
    }
    13 => {
    __pc = if ((key as u8) <= (env.fix::<u8>(aucTable + ((0 as u32) * 1)) as u8)) { 12 } else { 11 };
    }
    14 => {
    return aiLowIndex;
    __pc = 13;
    }
    15 => {
    __pc = if ((key as u8) >= (env.fix::<u8>(aucTable + ((((aiLowIndex as i32) + (1 as i32)) as u32) * 1)) as u8)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
    return 0;
}
