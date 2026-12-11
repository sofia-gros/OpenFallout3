pub fn g00510910_fn_0(env: &mut Env, first: u32, form: u32, third: u32, result: u32) -> bool {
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
    env.print(Str::Global(222), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.fix::<f32>(form + 36) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((form != PTR_NULL) && ((env.fix::<u8>(form + 4) as i32) == (6 as i32))) { 4 } else { 3 };
    }
    6 => {
    let __t2 = env.g::<f64>(107);
    env.set_fix::<f64>(result, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
