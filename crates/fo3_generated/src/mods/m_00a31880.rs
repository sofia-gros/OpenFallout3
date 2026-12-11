pub fn g00a31880_m_IncRefCount_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a31880_m_DecRefCount_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((({ let __v = env.fix::<i32>((((this_ + 4) as u32) as u32)) - 1; env.set_fix::<i32>((((this_ + 4) as u32) as u32), __v); __v }) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a31880_m_FUN_00a31880_0(env: &mut Env, this_: u32, src: u32) -> u32 {
    let mut pOldRef0: u32 = 0;
    let mut pOldRef1: u32 = 0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u8>(src + 13);
    env.set_fix::<u8>(this_ + 13, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u8>(src + 12);
    env.set_fix::<u8>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<u32>(src + 8);
    env.set_fix::<u32>(this_ + 8, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 4) != 0) { 5 } else { 4 };
    }
    7 => {
    let __t4 = env.fix::<u32>(src + 4);
    env.set_fix::<u32>(this_ + 4, __t4);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if (pOldRef1 != 0) { 8 } else { 7 };
    }
    10 => {
    __pc = if (pOldRef1 != env.fix::<u32>(src + 4)) { 9 } else { 4 };
    }
    11 => {
    pOldRef1 = env.fix::<u32>(this_ + 4);
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(this_ + 0) != 0) { 12 } else { 11 };
    }
    14 => {
    let __t5 = env.fix::<u32>(src + 0);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = if (pOldRef0 != 0) { 15 } else { 14 };
    }
    17 => {
    __pc = if (pOldRef0 != env.fix::<u32>(src + 0)) { 16 } else { 11 };
    }
    18 => {
    pOldRef0 = env.fix::<u32>(this_ + 0);
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a31880_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
