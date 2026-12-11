pub fn g0056ca80_m_FUN_0056ca80_0(env: &mut Env, this_: u32, key: i32, ausValue: u16) -> () {
    let mut idx: u32 = 0;
    let mut item: u32 = 0;
    let mut count: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(this_ + 12);
    env.set_fix::<u32>(this_ + 12, ((__t1) + 1));
    __pc = 0;
    }
    2 => {
    let __t2 = item;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((idx as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((idx as u32) * 4));
    env.set_fix::<u32>(item + 0, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t4 = g0056ca80_vdisp_2(env, this_);
    item = __t4;
    __pc = 4;
    }
    6 => {
    __pc = if (item != PTR_NULL) { 11 } else { 5 };
    }
    7 => {
    let __t5 = env.fix::<u32>(item + 0);
    item = __t5;
    __pc = 6;
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    let __t6 = ausValue;
    env.set_fix::<u16>(item + 8, __t6);
    __pc = 8;
    }
    10 => {
    __pc = if g0056ca80_vdisp_3(env, this_, key, env.fix::<i32>(item + 4)) { 9 } else { 7 };
    }
    11 => {
    let __t7 = count;
    count = ((__t7) + 1);
    __pc = 10;
    }
    12 => {
    count = (0 as u32);
    __pc = 6;
    }
    13 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((idx as u32) * 4));
    __pc = 12;
    }
    14 => {
    idx = g0056ca80_vdisp_4(env, this_, key);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g0056ca80_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u16) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0056ca80_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g0056ca80_vdisp_3(env: &mut Env, obj: u32, a0: i32, a1: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g0056ca80_vdisp_4(env: &mut Env, obj: u32, a0: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
