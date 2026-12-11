pub fn g005df1f0_m_FUN_005df1f0_0(env: &mut Env, this_: u32, key: u16) -> bool {
    let mut hashIndex: u32 = 0;
    let mut item: u32 = 0;
    let mut prior: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 21;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    let __t1 = ((env.fix::<u32>(this_ + 12) as u32) - (1 as u32));
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t2 = env.fix::<u32>(item + 0);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((hashIndex as u32) * 4)), __t2);
    __pc = 5;
    }
    7 => {
    return true;
    __pc = 1;
    }
    8 => {
    let __t3 = ((env.fix::<u32>(this_ + 12) as u32) - (1 as u32));
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    let __t4 = env.fix::<u32>(next + 0);
    env.set_fix::<u32>(prior + 0, __t4);
    __pc = 10;
    }
    12 => {
    __pc = if (next != 0) { 11 } else { 1 };
    }
    13 => {
    __pc = if ((next != 0) && (!g005df1f0_vdisp_3(env, this_, key, env.fix::<u16>(next + 4)))) { 15 } else { 12 };
    }
    14 => {
    let __t5 = env.fix::<u32>(next + 0);
    next = __t5;
    __pc = 13;
    }
    15 => {
    let __t6 = next;
    prior = __t6;
    __pc = 14;
    }
    16 => {
    next = env.fix::<u32>(prior + 0);
    __pc = 13;
    }
    17 => {
    prior = item;
    __pc = 16;
    }
    18 => {
    __pc = if g005df1f0_vdisp_3(env, this_, key, env.fix::<u16>(item + 4)) { 6 } else { 17 };
    }
    19 => {
    __pc = if (item != 0) { 18 } else { 1 };
    }
    20 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((hashIndex as u32) * 4));
    __pc = 19;
    }
    21 => {
    hashIndex = g005df1f0_vdisp_4(env, this_, key);
    __pc = 20;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005df1f0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g005df1f0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g005df1f0_vdisp_3(env: &mut Env, obj: u32, a0: u16, a1: u16) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g005df1f0_vdisp_4(env: &mut Env, obj: u32, a0: u16) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
