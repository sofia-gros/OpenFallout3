pub fn g007bb290_m_FUN_007bb290_0(env: &mut Env, this_: u32, key: u32, value: i32) -> bool {
    let mut item: u32 = 0;
    let mut entry: u32 = 0;
    let mut candidate: i32 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = env.fix::<u32>(item + 4);
    item = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (item != PTR_NULL) { 8 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((((value as i32) == (candidate as i32)) || ((value as i32) == ((-1) as i32))) || ((candidate as i32) == ((-1) as i32))) { 4 } else { 2 };
    }
    6 => {
    candidate = env.fix::<i32>(entry + 4);
    __pc = 5;
    }
    7 => {
    __pc = if ((entry != PTR_NULL) && ((key as u32) == (env.fix::<u32>(entry + 0) as u32))) { 6 } else { 2 };
    }
    8 => {
    entry = env.fix::<u32>(item + 0);
    __pc = 7;
    }
    9 => {
    item = this_;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
