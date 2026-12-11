pub fn g00765e40_m_FUN_00765e40_0(env: &mut Env, this_: u32, b: bool) -> () {
    let mut a: u32 = 0;
    let mut c: u32 = 0;
    let mut w: u32 = 0;
    let mut w18: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if b { 2 } else { 0 };
    }
    4 => {
    let __t1 = ((env.fix::<u32>(c + 48) as u32) | (2 as u32));
    env.set_fix::<u32>(c + 48, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = ((env.fix::<u32>(a + 48) as u32) | (2 as u32));
    env.set_fix::<u32>(a + 48, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = ((env.fix::<u32>(w18 + 48) as u32) | (2 as u32));
    env.set_fix::<u32>(w18 + 48, __t3);
    __pc = 5;
    }
    7 => {
    __pc = if (c != PTR_NULL) { 6 } else { 3 };
    }
    8 => {
    __pc = if (a != PTR_NULL) { 7 } else { 3 };
    }
    9 => {
    __pc = if (w18 != PTR_NULL) { 8 } else { 3 };
    }
    10 => {
    w18 = env.fix::<u32>(w + 24);
    __pc = 9;
    }
    11 => {
    __pc = if (w != PTR_NULL) { 10 } else { 3 };
    }
    12 => {
    w = g00765e40_vdisp_3(env, env.fix::<u32>(this_ + 96));
    __pc = 11;
    }
    13 => {
    c = g00765e40_vdisp_4(env, env.fix::<u32>(this_ + 96));
    __pc = 12;
    }
    14 => {
    a = g00765e40_vdisp_5(env, env.fix::<u32>(this_ + 96));
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    _ => { break; }
    }
    }
}

pub fn g00765e40_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00765e40_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00765e40_vdisp_3(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00765e40_vdisp_4(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00765e40_vdisp_5(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00765e40_vdisp_6(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
