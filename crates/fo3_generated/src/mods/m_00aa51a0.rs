pub fn g00aa51a0_m__TaskObj_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.fix::<u32>(this_ + 36);
    if __t1 != PTR_NULL {
    g00aa51a0_vdisp_2(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    let __t2: u32 = env.fix::<u32>(this_ + 32);
    if __t2 != PTR_NULL {
    g00aa51a0_vdisp_2(env, __t2);
    }
    let _ = ();
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00aa51a0_m_FUN_00aa51a0_0(env: &mut Env, this_: u32) -> () {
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
    let __t1 = (env.obj_base(211, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00aa51a0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
