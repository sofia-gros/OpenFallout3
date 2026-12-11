pub fn g005143b0_fn_0(env: &mut Env, a: i32, b: i32, c: i32, out: u32) -> bool {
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
    env.print(Str::Global(217), env.fix::<f64>(out));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(out, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.g::<u8>(216) as i32) == (1 as i32)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(out, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
