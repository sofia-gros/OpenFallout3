pub fn g004243d0_m_FUN_004243d0_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (env.fix::<u32>(this_ + 52) + 12);
    p = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 52) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g004243d0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
