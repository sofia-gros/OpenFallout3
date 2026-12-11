pub fn g007bcb00_m_FUN_007bcb00_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut result: u32 = 0;
    let mut node: u32 = 0;
    let mut next: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 13;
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
    let __t1 = next;
    node = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = ((item + 8) as u32);
    result = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((item != PTR_NULL) && (env.fix::<u32>(item + 0) == key)) { 4 } else { 3 };
    }
    6 => {
    item = (env.fix::<u32>(node + 0) as u32);
    __pc = 5;
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if ((!(next != PTR_NULL)) && (!(env.fix::<u32>(node + 0) != PTR_NULL))) { 7 } else { 6 };
    }
    9 => {
    next = env.fix::<u32>(node + 4);
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    __pc = if (!(node != PTR_NULL)) { 10 } else { 9 };
    }
    12 => {
    node = (env.ptr_add((this_ as u32), (156 as i64)) as u32);
    __pc = 2;
    }
    13 => {
    result = (0 as u32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
