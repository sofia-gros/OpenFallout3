pub fn g009cd160_fn_0(env: &mut Env, apFirst: u32, apSecond: u32, apThird: u32, apDispatch: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g009cd160_vdisp_1(env, apDispatch, apFirst, apSecond);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g009cd160_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
