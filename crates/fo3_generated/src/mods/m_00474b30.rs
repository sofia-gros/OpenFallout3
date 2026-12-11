pub fn g00474b30_m_FUN_00474b30_0(env: &mut Env, this_: u32, key: i32) -> u32 {
    let mut found: u32 = 0;
    let mut current: u32 = 0;
    let mut next: u32 = 0;
    let mut value: u32 = 0;
    let mut result: u32 = 0;
    let mut currentEntry: u32 = 0;
    let mut __pc: u32 = 26;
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
    __pc = if (!(result != PTR_NULL)) { 11 } else { 1 };
    }
    3 => {
    let __t1 = (next as u32);
    currentEntry = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = value;
    result = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((value != PTR_NULL) && ((env.fix::<i32>(value + ((1 as u32) * 4)) as i32) == (1 as i32))) { 4 } else { 3 };
    }
    6 => {
    value = (env.fix::<i32>(currentEntry + ((0 as u32) * 4)) as u32);
    __pc = 5;
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if ((!(next != PTR_NULL)) && (!(env.fix::<i32>(currentEntry + ((0 as u32) * 4)) != 0))) { 7 } else { 6 };
    }
    9 => {
    next = (env.fix::<i32>(currentEntry + ((1 as u32) * 4)) as u32);
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    __pc = if (!(currentEntry != PTR_NULL)) { 10 } else { 9 };
    }
    12 => {
    currentEntry = env.ptr_add(found, (((1 as i64)) * 4));
    __pc = 11;
    }
    13 => {
    __pc = if (found != PTR_NULL) { 12 } else { 1 };
    }
    14 => {
    result = (0 as u32);
    __pc = 13;
    }
    15 => {
    let __t4 = env.fix::<u32>(current + 4);
    current = __t4;
    __pc = 16;
    }
    16 => {
    __pc = if (current != PTR_NULL) { 24 } else { 14 };
    }
    17 => {
    let __t3 = value;
    found = __t3;
    __pc = 15;
    }
    18 => {
    __pc = if ((value != PTR_NULL) && ((env.fix::<i32>(value) as i32) == (key as i32))) { 17 } else { 15 };
    }
    19 => {
    value = env.fix::<u32>(current + 0);
    __pc = 18;
    }
    20 => {
    __pc = 14;
    }
    21 => {
    __pc = if ((!(next != PTR_NULL)) && (!(env.fix::<u32>(current + 0) != PTR_NULL))) { 20 } else { 19 };
    }
    22 => {
    next = env.fix::<u32>(current + 4);
    __pc = 21;
    }
    23 => {
    __pc = 14;
    }
    24 => {
    __pc = if (found != PTR_NULL) { 23 } else { 22 };
    }
    25 => {
    current = this_;
    __pc = 16;
    }
    26 => {
    found = (0 as u32);
    __pc = 25;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
