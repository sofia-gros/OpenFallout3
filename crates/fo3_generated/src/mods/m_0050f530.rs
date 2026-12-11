pub fn g0050f530_fn_0(env: &mut Env, arg0: i32, arg1: i32, arg2: i32, result: u32) -> bool {
    let mut __pc: u32 = 4;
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
    env.print(Str::Global(286), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 0.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
