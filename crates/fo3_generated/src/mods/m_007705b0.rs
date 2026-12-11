pub fn g007705b0_m_FUN_007705b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 10;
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
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    return item;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(item + 16) == env.fix::<u32>(this_ + 64)) && ((env.fix::<i32>(item + 32) as i32) == (1 as i32))) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(item != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    item = (env.fix::<u32>(node + 0) as u32);
    __pc = 7;
    }
    9 => {
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    node = ((this_ + 2304) as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
