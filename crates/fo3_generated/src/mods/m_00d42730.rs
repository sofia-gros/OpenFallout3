pub fn g00d42730_fn_0(env: &mut Env, a1: i32, a2: i32, aiUnused: i32, apObj: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00d42730_vdisp_1(env, apObj, a1, a2);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00d42730_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
