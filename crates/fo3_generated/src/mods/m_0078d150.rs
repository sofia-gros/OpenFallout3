pub fn g0078d150_m_FUN_0078d150_0(env: &mut Env, this_: u32, a: i32, b: i32, k: u32) -> u32 {
    let mut n: u32 = 0;
    let mut found: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 12;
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
    return found;
    __pc = 1;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 9 } else { 2 };
    }
    4 => {
    let __t1 = it;
    found = __t1;
    __pc = 3;
    }
    5 => {
    __pc = if (((env.fix::<i32>(it + 12) as i32) == (a as i32)) && ((env.fix::<i32>(it + 8) as i32) == (b as i32))) { 4 } else { 3 };
    }
    6 => {
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 5;
    }
    7 => {
    __pc = 2;
    }
    8 => {
    __pc = if ((!(it != PTR_NULL)) || (found != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    it = env.fix::<u32>(n + 0);
    __pc = 8;
    }
    10 => {
    found = (0 as u32);
    __pc = 3;
    }
    11 => {
    n = env.fix::<u32>((this_ + 68) + ((k as u32) * 4));
    __pc = 10;
    }
    12 => {
    __pc = if ((k as u32) <= (5 as u32)) { 11 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
