pub fn g005685e0_fn_0(env: &mut Env, a: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>((env.ptr_add((a as u32), (784 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (a != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
