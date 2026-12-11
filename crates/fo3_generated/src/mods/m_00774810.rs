pub fn g00774810_m_FUN_00774810_0(env: &mut Env, this_: u32, key: i32, value: i8) -> () {
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (n != PTR_NULL) { 8 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 1;
    }
    3 => {
    return;
    __pc = 2;
    }
    4 => {
    let __t2 = value;
    env.set_fix::<i8>(it + 4, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(it + 0) as i32) == (key as i32)) { 4 } else { 2 };
    }
    6 => {
    return;
    __pc = 5;
    }
    7 => {
    __pc = if (!(it != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    it = (env.fix::<u32>(n + 0) as u32);
    __pc = 7;
    }
    9 => {
    return;
    __pc = 8;
    }
    10 => {
    __pc = if (!(n != PTR_NULL)) { 9 } else { 8 };
    }
    11 => {
    n = env.fix::<u32>(this_ + 2304);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
