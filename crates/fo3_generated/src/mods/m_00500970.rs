pub fn g00500970_m_FUN_00500970_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut count: i32 = 0;
    let mut node: u32 = 0;
    let mut otherCount: i32 = 0;
    let mut current: u32 = 0;
    let mut found: bool = false;
    let mut candidate: u32 = 0;
    let mut __pc: u32 = 29;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t3 = env.fix::<u32>(current + 4);
    current = __t3;
    __pc = 3;
    }
    3 => {
    __pc = if (current != PTR_NULL) { 10 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (!found) { 4 } else { 2 };
    }
    6 => {
    let __t2 = env.fix::<u32>(candidate + 4);
    candidate = __t2;
    __pc = 7;
    }
    7 => {
    __pc = if ((!found) && (candidate != PTR_NULL)) { 8 } else { 5 };
    }
    8 => {
    let __t1 = ((({ let __a = (env.fix::<u32>(current + 0) as u32); let __b = (env.fix::<u32>(candidate + 0) as u32); let __n = 12 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) as i32) == (0 as i32));
    found = __t1;
    __pc = 6;
    }
    9 => {
    candidate = other;
    __pc = 7;
    }
    10 => {
    found = false;
    __pc = 9;
    }
    11 => {
    current = this_;
    __pc = 3;
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    __pc = if ((count as i32) != (otherCount as i32)) { 12 } else { 11 };
    }
    14 => {
    __pc = if (node != PTR_NULL) { 17 } else { 13 };
    }
    15 => {
    let __t4 = env.fix::<u32>(node + 4);
    node = __t4;
    __pc = 14;
    }
    16 => {
    otherCount = ((otherCount) + 1);
    __pc = 15;
    }
    17 => {
    __pc = if (env.fix::<u32>(node + 0) != PTR_NULL) { 16 } else { 15 };
    }
    18 => {
    let __t5 = other;
    node = __t5;
    __pc = 17;
    }
    19 => {
    otherCount = 0;
    __pc = 18;
    }
    20 => {
    __pc = if (node != PTR_NULL) { 23 } else { 19 };
    }
    21 => {
    let __t6 = env.fix::<u32>(node + 4);
    node = __t6;
    __pc = 20;
    }
    22 => {
    count = ((count) + 1);
    __pc = 21;
    }
    23 => {
    __pc = if (env.fix::<u32>(node + 0) != PTR_NULL) { 22 } else { 21 };
    }
    24 => {
    node = this_;
    __pc = 23;
    }
    25 => {
    count = 0;
    __pc = 24;
    }
    26 => {
    return false;
    __pc = 25;
    }
    27 => {
    __pc = if ((((!(env.fix::<u32>(this_ + 4) != PTR_NULL)) && (!(env.fix::<u32>(this_ + 0) != PTR_NULL))) && (!(env.fix::<u32>(other + 4) != PTR_NULL))) && (!(env.fix::<u32>(other + 0) != PTR_NULL))) { 26 } else { 25 };
    }
    28 => {
    return true;
    __pc = 27;
    }
    29 => {
    __pc = if (!(other != PTR_NULL)) { 28 } else { 27 };
    }
    _ => { break; }
    }
    }
    return false;
}
