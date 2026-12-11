pub fn g00a4d210_fn_0(env: &mut Env, pkTarget: u32) -> bool {
    let mut p: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (p == env.obj_base(3, 8)) { 4 } else { 2 };
    }
    6 => {
    p = g00a4d210_vdisp_1(env, pkTarget);
    __pc = 3;
    }
    7 => {
    return false;
    __pc = 6;
    }
    8 => {
    __pc = if (!(pkTarget != PTR_NULL)) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a4d210_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
