pub fn g00513650_fn_0(env: &mut Env, a: i32, b: i32, c: i32, out: u32) -> bool {
    let mut __pc: u32 = 5;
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
    env.print(Str::Global(228), ((env.x87_to_i64(env.fix::<f64>(out)) as i32) as f64));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.fix::<u32>((env.gptr(19) as u32) + 2332) as f64);
    env.set_fix::<f64>(out, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(out, __t2);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
