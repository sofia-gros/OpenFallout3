pub fn g00a483b0_fn_0(env: &mut Env, holder: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.fix::<u32>(holder);
    if __t1 != PTR_NULL {
    g00a483b0_vdisp_1(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(holder) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a483b0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
