pub fn g0050fbe0_fn_0(env: &mut Env, arg0: u32, object: u32, arg2: u32, output: u32) -> bool {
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
    env.print(Str::Global(315), env.fix::<f64>(output));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(output, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((object != PTR_NULL) && (((env.fix::<u8>(object + 60) as i32) & (1 as i32)) != 0)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(output, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
