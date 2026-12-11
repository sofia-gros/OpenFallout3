pub fn g00511e90_fn_0(env: &mut Env, object: u32, param2: u32, param3: u32, result: u32) -> bool {
    let mut __pc: u32 = 7;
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
    env.print(Str::Global(365), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if (env.g::<i8>(366) != 0) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((g00511e90_vdisp_1(env, object) != 0) && (env.fix::<u8>(object + 321) != 0)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (object != PTR_NULL) { 5 } else { 3 };
    }
    7 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00511e90_vdisp_1(env: &mut Env, obj: u32) -> i8 {
    let __v = env.fix::<u32>(obj);

    0
}
