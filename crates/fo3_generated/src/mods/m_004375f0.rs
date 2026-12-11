pub fn g004375f0_m_FUN_0049fac0_1(env: &mut Env, this_: u32, item: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = item;
    env.set_fix::<u32>((this_ + 0) + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g004375f0_m_FUN_004375f0_0(env: &mut Env, this_: u32, key: u32, count: i16) -> () {
    let mut node: u32 = 0;
    let mut a: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = count;
    env.set_fix::<i16>(item + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = key;
    env.set_fix::<u32>(item + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3: u32 = env.alloc(8);
    item = __t3;
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<u32>(node + 4);
    node = __t5;
    __pc = 6;
    }
    6 => {
    __pc = if ((node != PTR_NULL) && (env.fix::<u32>(node + 0) != PTR_NULL)) { 10 } else { 4 };
    }
    7 => {
    return;
    __pc = 5;
    }
    8 => {
    let __t4 = ((env.fix::<i16>(a + 4) as i16) + (count as i16));
    env.set_fix::<i16>(a + 4, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(a + 0) == key) { 8 } else { 5 };
    }
    10 => {
    a = env.fix::<u32>(node + 0);
    __pc = 9;
    }
    11 => {
    node = ((this_ + 156) + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
