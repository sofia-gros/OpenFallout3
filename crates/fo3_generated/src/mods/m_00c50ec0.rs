pub fn g00c50ec0_m_FindItemIndex_0(env: &mut Env, this_: u32, key: i32) -> i32 {
    let mut n: u32 = 0;
    let mut i: u32 = 0;
    let mut pItem: u32 = 0;
    let mut item: i32 = 0;
    let mut value: i32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (n as u32)) { 8 } else { 1 };
    }
    4 => {
    return (i as i32);
    __pc = 2;
    }
    5 => {
    __pc = if ((value as i32) == (key as i32)) { 4 } else { 2 };
    }
    6 => {
    value = item;
    __pc = 5;
    }
    7 => {
    item = env.fix::<i32>(pItem);
    __pc = 6;
    }
    8 => {
    pItem = (env.fix::<u32>(this_ + 160) + ((i as u32) * 4));
    __pc = 7;
    }
    9 => {
    let __t2 = (0 as u32);
    i = __t2;
    __pc = 3;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    n = (env.fix::<u16>(this_ + 168) as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
