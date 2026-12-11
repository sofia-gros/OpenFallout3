pub fn g00a82760_fn_0(env: &mut Env, p: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(p);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
