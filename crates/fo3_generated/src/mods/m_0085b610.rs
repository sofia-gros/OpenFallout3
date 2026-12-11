pub fn g0085b610_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_gptr(13, __t1);
    __pc = 0;
    }
    2 => {
    let __t2: u32 = env.gptr(13);
    if __t2 != PTR_NULL {
    g0085b610_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0085b610_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
