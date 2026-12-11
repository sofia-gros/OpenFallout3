pub fn g00434080_m_FUN_00434080_0(env: &mut Env, this_: u32, obj: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = obj;
    env.set_fix::<u32>(this_ + 188, __t1);
    __pc = 0;
    }
    2 => {
    let __t2: u32 = env.fix::<u32>(this_ + 188);
    if __t2 != PTR_NULL {
    g00434080_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 188) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g00434080_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
