pub fn g0056c440_m_FUN_0056c440_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = value;
    env.set_fix::<u32>(p + 28, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = (env.fix::<u32>(this_ + 8) + 16);
    __pc = 3;
    }
    5 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g0056c440_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
