pub fn g0043ea90_m_FUN_0043ea90_0(env: &mut Env, this_: u32, key: i32, mut occurrence: u32) -> u32 {
    let mut node: u32 = 0;
    let mut item: u32 = 0;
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
    __pc = if (node != PTR_NULL) { 10 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    occurrence = ((occurrence) - 1);
    __pc = 3;
    }
    5 => {
    return item;
    __pc = 4;
    }
    6 => {
    __pc = if (!(occurrence != 0)) { 5 } else { 4 };
    }
    7 => {
    __pc = if ((env.fix::<i32>(item + 56) as i32) == (key as i32)) { 6 } else { 3 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (!(item != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    item = env.fix::<u32>(node + 0);
    __pc = 9;
    }
    11 => {
    node = (this_ + 324);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
