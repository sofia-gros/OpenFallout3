pub fn g00773130_m_FUN_00773130_0(env: &mut Env, this_: u32, k: i32) -> u32 {
    let mut found: u32 = 0;
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 12;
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
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 8 } else { 1 };
    }
    4 => {
    let __t1 = it;
    found = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i32>(it + 0) as i32) == (k as i32)) { 4 } else { 2 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if ((!(it != PTR_NULL)) || (found != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    it = (env.fix::<u32>(n + 0) as u32);
    __pc = 7;
    }
    9 => {
    n = ((this_ + 1392) + 0);
    __pc = 3;
    }
    10 => {
    return found;
    __pc = 9;
    }
    11 => {
    __pc = if (!((this_ + 1392) != PTR_NULL)) { 10 } else { 9 };
    }
    12 => {
    found = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
