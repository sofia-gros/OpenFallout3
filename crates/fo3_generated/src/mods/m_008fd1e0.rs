pub fn g008fd1e0_m_GetHavok_3(env: &mut Env, this_: u32) -> u32 {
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

pub fn g008fd1e0_m_GetChild_2(env: &mut Env, this_: u32, i: i32) -> u32 {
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
    pkHavok = g008fd1e0_m_GetHavok_3(env, this_);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008fd1e0_m_GetChildCount_4(env: &mut Env, this_: u32) -> i32 {
    let mut pkHavok: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (pkHavok != PTR_NULL) { g008fd1e0_vdisp_5(env, (pkHavok + 16)) } else { 0 });
    __pc = 0;
    }
    2 => {
    pkHavok = g008fd1e0_m_GetHavok_3(env, this_);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008fd1e0_m_ApplyToChildren_0(env: &mut Env, this_: u32, iArg1: i32) -> () {
    let mut iChildCount: i32 = 0;
    let mut i: i32 = 0;
    let mut pkChild: u32 = 0;
    let mut pkWrapper: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (iChildCount as i32)) { 6 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if (pkWrapper != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    pkWrapper = (if (pkChild != PTR_NULL) { env.fix::<u32>(pkChild + 8) } else { (0 as u32) });
    __pc = 4;
    }
    6 => {
    pkChild = g008fd1e0_m_GetChild_2(env, this_, i);
    __pc = 5;
    }
    7 => {
    i = 0;
    __pc = 2;
    }
    8 => {
    iChildCount = g008fd1e0_m_GetChildCount_4(env, this_);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g008fd1e0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g008fd1e0_vdisp_5(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
