pub fn g00748f40_m_FUN_00748f40_0(env: &mut Env, this_: u32) -> () {
    let mut a: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let _ = a;
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if (!(env.fix::<i32>(this_ + 52) != 0)) { 3 } else { 1 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if (a != PTR_NULL) { 2 } else { 6 };
    }
    8 => {
    a = env.fix::<u32>(env.fix::<u32>(this_ + 48) + 96);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00748f40_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00748f40_vdisp_2(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00748f40_vdisp_3(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00748f40_vdisp_4(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
