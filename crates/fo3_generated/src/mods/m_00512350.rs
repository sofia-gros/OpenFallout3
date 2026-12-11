pub fn g00512350_fn_0(env: &mut Env, a: u32, b: u32, c: u32, result: u32) -> bool {
    let mut __pc: u32 = 2;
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
    let __t1 = 0.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
