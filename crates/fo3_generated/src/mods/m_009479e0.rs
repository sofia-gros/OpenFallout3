pub fn g009479e0_m_FUN_009a1a00_1(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1;
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g009479e0_m_ByteFlag_9479e0_3(env: &mut Env, this_: u32, v: bool) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i8>(this_ + 0, ((v) as i8));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g009479e0_m_DecRef_5(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i16>(this_ + 6) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    env.set_fix::<i16>(this_ + 6, ((env.fix::<i16>(this_ + 6)) - 1));
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<i16>(this_ + 4) != 0) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g009479e0_m_IncRef_7(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_fix::<i16>(this_ + 6, ((env.fix::<i16>(this_ + 6)) + 1));
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i16>(this_ + 4) != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g009479e0_m_FUN_009479e0_0(env: &mut Env, this_: u32, apOwner: u32) -> () {
    let result: u32 = env.alloc(8);
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (env.fix::<i32>(result + 4) as u16);
    env.set_fix::<u16>(this_ + 30, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.fix::<i32>(result + 0) as u16);
    env.set_fix::<u16>(this_ + 28, __t2);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t3 = apOwner;
    env.set_fix::<u32>(this_ + 24, __t3);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(this_ + 24) != PTR_NULL) { 7 } else { 6 };
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = if (apOwner != PTR_NULL) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
}

pub fn g009479e0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009479e0_vdisp_6(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
