pub fn g0096ab90_m_GetAction_3(env: &mut Env, this_: u32, position: i32, state: u32) -> u32 {
    let mut source: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (entry != PTR_NULL) { env.fix::<u32>(entry + 8) } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    entry = g0096ab90_vdisp_4(env, (source + 16), position, state);
    __pc = 1;
    }
    3 => {
    return (0 as u32);
    __pc = 2;
    }
    4 => {
    __pc = if (!(source != PTR_NULL)) { 3 } else { 2 };
    }
    5 => {
    source = (if (this_ != PTR_NULL) { env.fix::<u32>(this_ + 8) } else { (0 as u32) });
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0096ab90_m_FUN_0096ab90_0(env: &mut Env, this_: u32, argument: u32) -> () {
    let state: u32 = env.alloc(512);
    let mut arg: u32 = 0;
    let mut position: i32 = 0;
    let mut keepGoing: bool = false;
    let mut action: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (keepGoing && ((position as i32) != ((-1) as i32))) { 6 } else { 0 };
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = false;
    keepGoing = __t1;
    __pc = 1;
    }
    4 => {
    __pc = if (action != PTR_NULL) { 2 } else { 3 };
    }
    5 => {
    let __t2 = g0096ab90_vdisp_2(env, ((if (this_ != PTR_NULL) { env.fix::<u32>(this_ + 8) } else { (0 as u32) }) + 16), position);
    position = __t2;
    __pc = 4;
    }
    6 => {
    action = g0096ab90_m_GetAction_3(env, this_, position, state);
    __pc = 5;
    }
    7 => {
    keepGoing = true;
    __pc = 1;
    }
    8 => {
    position = g0096ab90_vdisp_5(env, ((if (this_ != PTR_NULL) { env.fix::<u32>(this_ + 8) } else { (0 as u32) }) + 16));
    __pc = 7;
    }
    9 => {
    arg = argument;
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g0096ab90_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0096ab90_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g0096ab90_vdisp_4(env: &mut Env, obj: u32, a0: i32, a1: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g0096ab90_vdisp_5(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
