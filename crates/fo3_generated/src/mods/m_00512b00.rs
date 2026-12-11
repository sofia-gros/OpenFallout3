pub fn g00512b00_fn_0(env: &mut Env, a: i32, b: i32, c: i32, result: u32) -> bool {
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
    env.print(Str::Global(289), env.fix::<f64>(result));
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
