pub fn g00cbfba0_m_hkRefObjCBFB_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as i16);
    env.set_fix::<i16>(this_ + 6, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00cbfba0_m_FUN_00cbfba0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    g00cbfba0_m_hkRefObjCBFB_1(env, this_);
    env.set_fix::<i32>(this_ + 32, 0);
    break;
    }
    _ => { break; }
    }
    }
}
