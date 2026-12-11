pub fn g00513310_fn_0(env: &mut Env, obj: u32, a: u32, b: u32, result: u32) -> bool {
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
    env.print(Str::Lit("GetEmotion >> %0.2f"), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(378) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (-1.0f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (!(env.fix::<u8>(obj + 126) != 0)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = (g00513310_vdisp_1(env, obj) as f64);
    env.set_fix::<f64>(result, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if g00513310_vdisp_2(env, obj) { 6 } else { 3 };
    }
    8 => {
    let __t3 = 0.0f64;
    env.set_fix::<f64>(result, __t3);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00513310_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00513310_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
