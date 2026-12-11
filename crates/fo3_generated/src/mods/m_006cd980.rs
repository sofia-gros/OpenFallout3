pub fn g006cd980_m_FUN_006cd980_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = p;
    if __t1 != PTR_NULL {
    g006cd980_vdisp_1(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    p = env.fix::<u32>(this_ + 260);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g006cd980_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
