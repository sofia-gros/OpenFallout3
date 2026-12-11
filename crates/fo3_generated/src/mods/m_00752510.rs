pub fn g00752510_m_FUN_007ee180_3(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((a as i32) == (env.fix::<i32>(this_ + 8) as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00752510_m_FUN_00752510_0(env: &mut Env, this_: u32, context: u32) -> () {
    let mut current: u32 = 0;
    let mut recipient: u32 = 0;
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
    __pc = if (recipient != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    recipient = g00752510_vdisp_2(env, this_);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (current != PTR_NULL) { 5 } else { 4 };
    }
    7 => {
    current = env.fix::<u32>(this_ + 8);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00752510_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00752510_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
