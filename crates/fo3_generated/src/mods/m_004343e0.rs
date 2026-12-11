pub fn g004343e0_fn_0(env: &mut Env, param_1: i32, param_2: u32) -> bool {
    let mut result: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((result as i32) == (param_1 as i32));
    __pc = 0;
    }
    2 => {
    result = g004343e0_vdisp_1(env, param_2);
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if (param_2 == 0) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g004343e0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
