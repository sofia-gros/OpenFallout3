pub fn g00513200_fn_0(env: &mut Env, first: u32, second: u32, unused: i32, result: u32) -> bool {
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
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 1;
    }
    4 => {
    __pc = if ((first != PTR_NULL) && (first != second)) { 2 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
