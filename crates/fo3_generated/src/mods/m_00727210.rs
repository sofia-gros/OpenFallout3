pub fn g00727210_m_FUN_00723660_1(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    p = env.fix::<u32>(this_ + 4);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00727210_m_FUN_00727210_0(env: &mut Env, this_: u32) -> () {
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
    let __t1 = 14760500;
    env.set_fix::<i32>((this_ as u32), __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00727210_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
