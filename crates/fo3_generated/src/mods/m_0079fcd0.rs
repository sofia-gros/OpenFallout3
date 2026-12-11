pub fn g0079fcd0_m_FUN_0079fcd0_0(env: &mut Env, this_: u32, key: i32) -> u32 {
    let mut index: u32 = 0;
    let mut count: u32 = 0;
    let mut entries: u32 = 0;
    let mut currentKey: u32 = 0;
    let mut __pc: u32 = 11;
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
    __pc = if ((index as u32) < (count as u32)) { 6 } else { 1 };
    }
    3 => {
    let __t1 = env.ptr_add(currentKey, (((5 as i64)) * 4));
    currentKey = __t1;
    __pc = 2;
    }
    4 => {
    index = ((index) + 1);
    __pc = 3;
    }
    5 => {
    return (env.fix::<i32>((entries + ((index as u32) * 20)) + 0) as u32);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i32>(currentKey) as i32) == (key as i32)) { 5 } else { 4 };
    }
    7 => {
    currentKey = ((entries + ((0 as u32) * 20)) + 4);
    __pc = 6;
    }
    8 => {
    entries = env.fix::<u32>(this_ + 28);
    __pc = 7;
    }
    9 => {
    __pc = if ((count as u32) > (0 as u32)) { 8 } else { 1 };
    }
    10 => {
    count = env.fix::<u32>(this_ + 32);
    __pc = 9;
    }
    11 => {
    index = (0 as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
