pub fn g0046e6b0_fn_0(env: &mut Env, owner: u32) -> i32 {
    let mut target: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return g0046e6b0_vdisp_1(env, target);
    __pc = 1;
    }
    3 => {
    __pc = if (target != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    target = env.fix::<u32>(owner + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0046e6b0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
