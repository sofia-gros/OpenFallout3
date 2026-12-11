pub fn g00b5a980_fn_0(env: &mut Env, piLeft: u32, piRight: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>(piLeft) as i32) == (env.fix::<i32>(piRight) as i32))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
