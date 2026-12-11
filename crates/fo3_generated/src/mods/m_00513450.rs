pub fn g00513450_fn_0(env: &mut Env, actor: u32, value: u32, arg2: i32, result: u32) -> bool {
    let mut status: u32 = 0;
    let mut __pc: u32 = 8;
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
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (status != 0) { 2 } else { 1 };
    }
    4 => {
    env.print(Str::Global(282), (status as f64));
    __pc = 3;
    }
    5 => {
    __pc = if env.g::<bool>(165) { 4 } else { 3 };
    }
    6 => {
    status = ((g00513450_vdisp_1(env, actor, value)) as u32);
    __pc = 5;
    }
    7 => {
    __pc = if ((actor != PTR_NULL) && g00513450_vdisp_2(env, actor)) { 6 } else { 1 };
    }
    8 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00513450_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g00513450_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
