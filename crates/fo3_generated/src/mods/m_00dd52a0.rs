pub fn g00dd52a0_m_InitFromSource_0(env: &mut Env, this_: u32, pSource: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = g00dd52a0_vdisp_1(env, pSource);
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = pSource;
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t3 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t3);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00dd52a0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00dd52a0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
