pub fn g00b59d10_fn_0(env: &mut Env, p: u32, arg1: i32) -> i32 {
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
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<f32>((env.ptr_add(p, (88 as i64)) as u32)) as f64) > (0.0f32 as f64)) && (env.g::<i8>(9) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
