pub fn g006c0cf0_fn_0(env: &mut Env, param_1: i32) -> i32 {
    let mut val: f64 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return param_1;
    __pc = 0;
    }
    2 => {
    let __t1 = ((val as f64) / (env.g::<f64>(162) as f64));
    env.set_g::<f64>(163, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = ((val as f64) + (env.g::<f64>(161) as f64));
    val = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((param_1 as i32) < (0 as i32)) { 3 } else { 2 };
    }
    5 => {
    val = (param_1 as f64);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
