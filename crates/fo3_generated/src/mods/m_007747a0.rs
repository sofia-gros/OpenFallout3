pub fn g007747a0_m_FUN_007747a0_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut item: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 9;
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
    __pc = if (item != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(item + 4);
    item = __t1;
    __pc = 2;
    }
    4 => {
    return entry;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(entry + 0) as u32) == (key as u32)) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(entry != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    entry = (env.fix::<u32>(item + 0) as u32);
    __pc = 7;
    }
    9 => {
    item = (this_ + 1392);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
