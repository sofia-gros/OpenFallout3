pub fn g00511990_fn_0(env: &mut Env, arg0: i32, arg1: i32, arg2: i32, result: u32) -> bool {
    let mut global: u32 = 0;
    let mut object: u32 = 0;
    let mut value: f64 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    env.print(Str::Global(313), value);
    __pc = 2;
    }
    4 => {
    __pc = if env.g::<bool>(165) { 3 } else { 2 };
    }
    5 => {
    let __t1 = value;
    env.set_fix::<f64>(result, __t1);
    __pc = 4;
    }
    6 => {
    value = (env.fix::<f32>(object + 204) as f64);
    __pc = 5;
    }
    7 => {
    __pc = if (object != PTR_NULL) { 6 } else { 1 };
    }
    8 => {
    object = env.fix::<u32>(global + 104);
    __pc = 7;
    }
    9 => {
    __pc = if (global != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    global = (env.gptr(24) as u32);
    __pc = 9;
    }
    11 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return false;
}
