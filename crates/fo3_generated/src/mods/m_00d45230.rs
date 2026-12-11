pub fn g00d45230_m_FUN_00d45230_0(env: &mut Env, this_: u32, arg: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = this_;
    if __t1 != PTR_NULL {
    g00d45230_vdisp_1(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 16, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00d45230_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00d45230_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
