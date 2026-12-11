pub fn g00beabd0_m_FUN_00beabd0_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut node: u32 = 0;
    let mut entry: u32 = 0;
    let mut child: u32 = 0;
    let mut text: u32 = 0;
    let mut found: u32 = 0;
    let mut __pc: u32 = 14;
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
    __pc = if (node != PTR_NULL) { 13 } else { 1 };
    }
    3 => {
    return found;
    __pc = 2;
    }
    4 => {
    __pc = if (found != PTR_NULL) { 3 } else { 2 };
    }
    5 => {
    found = g00beabd0_m_FUN_00beabd0_0(env, child, key);
    __pc = 4;
    }
    6 => {
    return child;
    __pc = 5;
    }
    7 => {
    __pc = if ((text != PTR_NULL) && ((({ let __a = text; let __b = key; let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32))) { 6 } else { 5 };
    }
    8 => {
    text = env.fix::<u32>(child + 32);
    __pc = 7;
    }
    9 => {
    child = entry;
    __pc = 8;
    }
    10 => {
    let __t1 = env.fix::<u32>(node + 0);
    node = __t1;
    __pc = 9;
    }
    11 => {
    entry = env.fix::<u32>(node + 8);
    __pc = 10;
    }
    12 => {
    return (0 as u32);
    __pc = 11;
    }
    13 => {
    __pc = if (!(key != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    node = (env.fix::<u32>(this_ + 4) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
