pub fn g007654f0_m_FUN_007654f0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 96, __t1);
    __pc = 0;
    }
    2 => {
    let __t2: u32 = env.fix::<u32>(this_ + 96);
    if __t2 != PTR_NULL {
    g007654f0_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g007654f0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
