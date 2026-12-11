pub fn g00a53c90_m_GetNextEntry_0(env: &mut Env, this_: u32, ppCursor: u32, pKeyOut: u32, pFlagOut: u32) -> () {
    let mut node: u32 = 0;
    let mut i: u32 = 0;
    let mut p: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(ppCursor, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 4) as u32)) { 8 } else { 1 };
    }
    3 => {
    p = env.ptr_add(p, 4);
    __pc = 2;
    }
    4 => {
    i = ((i) + 1);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t2 = item;
    env.set_fix::<u32>(ppCursor, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if (item != 0) { 6 } else { 4 };
    }
    8 => {
    item = env.fix::<u32>(p);
    __pc = 7;
    }
    9 => {
    p = env.ptr_add(env.fix::<u32>(this_ + 8), (((i as i64)) * 4));
    __pc = 8;
    }
    10 => {
    return;
    __pc = 9;
    }
    11 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(ppCursor, __t3);
    __pc = 10;
    }
    12 => {
    __pc = if ((i as u32) >= (env.fix::<u32>(this_ + 4) as u32)) { 11 } else { 9 };
    }
    13 => {
    i = ((g00a53c90_vdisp_1(env, this_, env.fix::<u32>(node + 4)) as u32) + (1 as u32));
    __pc = 12;
    }
    14 => {
    return;
    __pc = 13;
    }
    15 => {
    let __t4 = env.fix::<u32>(node + 0);
    env.set_fix::<u32>(ppCursor, __t4);
    __pc = 14;
    }
    16 => {
    __pc = if (env.fix::<u32>(node + 0) != 0) { 15 } else { 13 };
    }
    17 => {
    let __t5 = env.fix::<u8>(node + 8);
    env.set_fix::<u8>(pFlagOut, __t5);
    __pc = 16;
    }
    18 => {
    let __t6 = env.fix::<u32>(node + 4);
    env.set_fix::<u32>(pKeyOut, __t6);
    __pc = 17;
    }
    19 => {
    node = env.fix::<u32>(ppCursor);
    __pc = 18;
    }
    _ => { break; }
    }
    }
}

pub fn g00a53c90_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
