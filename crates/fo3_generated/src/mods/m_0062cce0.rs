pub fn g0062cce0_fn_0(env: &mut Env, p: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>(p + 8) as i32) != (0 as i32))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
