pub fn g0078d220_m_FUN_0078d220_0(env: &mut Env, this_: u32, index: i32, key: i32) -> u16 {
    let mut found: u16 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u16);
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
    let __t2 = found;
    found = ((__t2) + 1);
    __pc = 3;
    }
    5 => {
    return found;
    __pc = 4;
    }
    6 => {
    __pc = if ((key as i32) == (env.fix::<i32>(node + 0) as i32)) { 5 } else { 4 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if ((!(env.fix::<u32>(node + 4) != PTR_NULL)) && (!(env.fix::<i32>(node + 0) != 0))) { 7 } else { 6 };
    }
    9 => {
    node = env.fix::<u32>((this_ + 68) + ((index as u32) * 4));
    __pc = 2;
    }
    10 => {
    found = (0 as u16);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
