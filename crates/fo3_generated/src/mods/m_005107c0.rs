pub fn g005107c0_fn_1(env: &mut Env) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u8>(674);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005107c0_fn_0(env: &mut Env, arg1: i32, arg2: i32, arg3: i32, result: u32) -> bool {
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
    env.print(Str::Lit("GetIsUsedItemActivate >> %0.2f"), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if (env.g::<i8>(327) != 0) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (g005107c0_fn_1(env) != 0) { 4 } else { 3 };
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
