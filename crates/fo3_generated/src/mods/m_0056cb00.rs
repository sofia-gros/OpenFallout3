pub fn g0056cb00_m_FUN_0056cb00_0(env: &mut Env, this_: u32, iterator: u32, key: u32, value: u32) -> () {
    let mut node: u32 = 0;
    let mut index: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(iterator, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((index as u32) < (env.fix::<u32>(this_ + 4) as u32)) { 7 } else { 1 };
    }
    3 => {
    index = ((index) + 1);
    __pc = 2;
    }
    4 => {
    return;
    __pc = 3;
    }
    5 => {
    let __t2 = next;
    env.set_fix::<u32>(iterator, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if (next != PTR_NULL) { 5 } else { 3 };
    }
    7 => {
    next = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((index as u32) * 4));
    __pc = 6;
    }
    8 => {
    index = ((g0056cb00_vdisp_1(env, this_, env.fix::<u32>(node + 12)) as u32) + (1 as u32));
    __pc = 2;
    }
    9 => {
    return;
    __pc = 8;
    }
    10 => {
    let __t3 = env.fix::<u32>(node + 4);
    env.set_fix::<u32>(iterator, __t3);
    __pc = 9;
    }
    11 => {
    __pc = if (env.fix::<u32>(node + 4) != PTR_NULL) { 10 } else { 8 };
    }
    12 => {
    let __t4 = (env.fix::<i32>(node + 8) as u16);
    env.set_fix::<u16>(value, __t4);
    __pc = 11;
    }
    13 => {
    let __t5 = env.fix::<u32>(node + 12);
    env.set_fix::<u32>(key, __t5);
    __pc = 12;
    }
    14 => {
    node = env.fix::<u32>(iterator);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g0056cb00_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
