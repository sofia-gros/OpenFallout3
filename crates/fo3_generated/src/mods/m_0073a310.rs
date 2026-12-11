pub fn g0073a310_m_FUN_0073a310_0(env: &mut Env, this_: u32, key: u32) -> bool {
    let mut found: bool = false;
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    __pc = if (node != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    let __t1 = true;
    found = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(item + 48) == key) { 3 } else { 2 };
    }
    5 => {
    let __t2 = env.fix::<u32>(node + 4);
    node = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if ((!(item != PTR_NULL)) || found) { 6 } else { 5 };
    }
    8 => {
    item = env.fix::<u32>(node + 0);
    __pc = 7;
    }
    9 => {
    node = env.fix::<u32>(this_ + 1084);
    __pc = 2;
    }
    10 => {
    found = false;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return false;
}
