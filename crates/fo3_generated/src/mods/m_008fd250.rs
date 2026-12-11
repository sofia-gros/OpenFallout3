pub fn g008fd250_m_GetHavok_4(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (this_ != PTR_NULL) { env.fix::<u32>(this_ + 8) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008fd250_m_GetChild_3(env: &mut Env, this_: u32, i: i32) -> u32 {
    let mut pkHavok: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (pkHavok != PTR_NULL) { env.fix::<u32>((env.fix::<u32>(pkHavok + 24) + ((i as u32) * 16)) + 0) } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    pkHavok = g008fd250_m_GetHavok_4(env, this_);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008fd250_m_GetChildCount_5(env: &mut Env, this_: u32) -> i32 {
    let mut pkHavok: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (pkHavok != PTR_NULL) { g008fd250_vdisp_6(env, (pkHavok + 16)) } else { 0 });
    __pc = 0;
    }
    2 => {
    pkHavok = g008fd250_m_GetHavok_4(env, this_);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008fd250_m_GetSelectedResult_0(env: &mut Env, this_: u32, iArg: i32) -> i32 {
    let mut result: i32 = 0;
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut pkChild: u32 = 0;
    let mut pkWrapper: u32 = 0;
    let mut pkSelected: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<i32>(this_ + 16) as i32) & (1 as i32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((result as i32) == (32 as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as u32) < (count as u32)) { 12 } else { 3 };
    }
    6 => {
    let __t2 = g008fd250_vdisp_1(env, pkSelected, iArg);
    result = __t2;
    __pc = 4;
    }
    7 => {
    __pc = if (pkSelected != PTR_NULL) { 6 } else { 4 };
    }
    8 => {
    pkSelected = g008fd250_vdisp_2(env, pkWrapper);
    __pc = 7;
    }
    9 => {
    pkWrapper = (if (pkChild != PTR_NULL) { (env.fix::<u32>(pkChild + 8) as u32) } else { (0 as u32) });
    __pc = 8;
    }
    10 => {
    pkChild = g008fd250_m_GetChild_3(env, this_, (i as i32));
    __pc = 9;
    }
    11 => {
    __pc = 3;
    }
    12 => {
    __pc = if ((result as i32) != (32 as i32)) { 11 } else { 10 };
    }
    13 => {
    i = (0 as u32);
    __pc = 5;
    }
    14 => {
    count = (g008fd250_m_GetChildCount_5(env, this_) as u32);
    __pc = 13;
    }
    15 => {
    result = 32;
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008fd250_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g008fd250_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g008fd250_vdisp_6(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
