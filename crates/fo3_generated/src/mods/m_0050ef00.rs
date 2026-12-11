pub fn g0050ef00_fn_0(env: &mut Env, arg0: u32, data: u32, arg2: u32, result: u32) -> bool {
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
    env.print(Str::Global(316), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.fix::<f32>(data + 60) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (env.g::<f32>(103) as f64);
    env.set_fix::<f64>(result, __t2);
    __pc = 3;
    }
    6 => {
    __pc = if (((data != PTR_NULL) && env.fix::<bool>(data + 40)) && ((env.fix::<f32>(data + 60) as f64) > (0.0f32 as f64))) { 4 } else { 5 };
    }
    _ => { break; }
    }
    }
    return false;
}
