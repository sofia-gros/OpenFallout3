pub fn g00515770_fn_0(env: &mut Env, thisObj: u32, arg1: u32, arg2: u32, result: u32) -> bool {
    let mut info: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.fix::<u32>(info + 16) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (info != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    info = g00515770_vdisp_1(env, thisObj);
    __pc = 3;
    }
    5 => {
    __pc = if ((thisObj != PTR_NULL) && g00515770_vdisp_2(env, thisObj)) { 4 } else { 1 };
    }
    6 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00515770_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00515770_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
