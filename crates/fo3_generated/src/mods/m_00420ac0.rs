pub fn g00420ac0_m_FUN_0041f440_1(env: &mut Env, this_: u32, key: i32) -> u32 {
    let mut result: u32 = 0;
    let mut current: u32 = 0;
    let mut value: u32 = 0;
    let mut __pc: u32 = 11;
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
    __pc = if (current != PTR_NULL) { 9 } else { 1 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = value;
    result = __t1;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(value + 0) as i32) == (key as i32)) { 4 } else { 2 };
    }
    6 => {
    let __t2 = env.fix::<u32>(current + 4);
    current = __t2;
    __pc = 5;
    }
    7 => {
    value = env.fix::<u32>(current + 0);
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if ((!(env.fix::<u32>(current + 4) != PTR_NULL)) && (!(env.fix::<u32>(current + 0) != PTR_NULL))) { 8 } else { 7 };
    }
    10 => {
    current = (this_ + 12);
    __pc = 2;
    }
    11 => {
    result = (0 as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00420ac0_m_Count_2(env: &mut Env, this_: u32) -> i32 {
    let mut count: i32 = 0;
    let mut n: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return count;
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    let __t1 = count;
    count = ((__t1) + 1);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(n + 0) != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    n = this_;
    __pc = 3;
    }
    7 => {
    count = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00420ac0_m_FUN_00420ac0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut o: u32 = 0;
    let mut n: u32 = 0;
    let mut item: u32 = 0;
    let mut found: u32 = 0;
    let mut __pc: u32 = 17;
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
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 11 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((({ let __a = (found as u32); let __b = (item as u32); let __n = 8 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) as i32) != (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if (!(found != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    found = g00420ac0_m_FUN_0041f440_1(env, (this_ as u32), env.fix::<i32>(item + 0));
    __pc = 7;
    }
    9 => {
    item = env.fix::<u32>(n + 0);
    __pc = 8;
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((!(env.fix::<u32>(n + 4) != PTR_NULL)) && (!(env.fix::<u32>(n + 0) != PTR_NULL))) { 10 } else { 9 };
    }
    12 => {
    n = (o + 12);
    __pc = 3;
    }
    13 => {
    return true;
    __pc = 12;
    }
    14 => {
    __pc = if ((g00420ac0_m_Count_2(env, (this_ + 12)) as i32) != (g00420ac0_m_Count_2(env, (o + 12)) as i32)) { 13 } else { 12 };
    }
    15 => {
    return true;
    __pc = 14;
    }
    16 => {
    __pc = if (!(o != PTR_NULL)) { 15 } else { 14 };
    }
    17 => {
    o = (other as u32);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return false;
}
