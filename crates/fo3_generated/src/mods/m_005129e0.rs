pub fn g005129e0_fn_0(env: &mut Env, unused1: u32, unused2: u32, unused3: u32, result: u32) -> bool {
    let mut __pc: u32 = 3;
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
    let __t1 = (env.g::<i32>(32) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (-1.0f64);
    env.set_fix::<f64>(result, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return false;
}
