pub fn g00a819e0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_gptr(2, __t1);
    __pc = 0;
    }
    2 => {
    let __t2: u32 = (env.gptr(2) as u32);
    if __t2 != PTR_NULL {
    g00a819e0_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 1;
    }
    3 => {
    __pc = if (env.gptr(2) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (env.gptr(2) != PTR_NULL) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a819e0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a819e0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
