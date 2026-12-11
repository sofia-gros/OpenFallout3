pub fn g0063d270_fn_0(env: &mut Env) -> i32 {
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
    return env.fix::<i32>((env.ptr_add((env.gptr(2) as u32), (128 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.gptr(2) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
