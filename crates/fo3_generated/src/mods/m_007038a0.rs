pub fn g007038a0_m_Empty_7(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((!(env.fix::<u32>(this_ + 4) != PTR_NULL)) && (!(env.fix::<u32>(this_ + 0) != PTR_NULL)));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g007038a0_m_FUN_007038a0_0(env: &mut Env, this_: u32, input: u32) -> () {
    let mut list: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((!(g007038a0_vdisp_2(env, env.fix::<u32>(this_ + 96)) != PTR_NULL)) && g007038a0_vdisp_3(env, env.fix::<u32>(this_ + 96))) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t1 = env.gptr(5);
    env.set_fix::<u32>(this_ + 104, __t1);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if (((list != PTR_NULL) && (!g007038a0_m_Empty_7(env, list))) && (env.fix::<u32>(this_ + 96) != PTR_NULL)) { 6 } else { 0 };
    }
    8 => {
    list = (input + 44);
    __pc = 7;
    }
    9 => {
    __pc = if (input != PTR_NULL) { 8 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g007038a0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g007038a0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g007038a0_vdisp_3(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g007038a0_vdisp_4(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32, a3: i32, a4: u8, a5: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g007038a0_vdisp_5(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g007038a0_vdisp_6(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
