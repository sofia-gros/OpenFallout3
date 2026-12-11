pub fn g00468fb0_fn_0(env: &mut Env) -> i32 {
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
    __pc = if ((env.gptr(10) != PTR_NULL) && (((env.fix::<u32>(env.gptr(10) + 416) as u32) & (1 as u32)) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
