pub fn g006193c0_fn_0(env: &mut Env) -> i32 {
    let mut m: u32 = 0;
    let mut __pc: u32 = 4;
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
    return env.fix::<i32>(m + 240);
    __pc = 1;
    }
    3 => {
    __pc = if ((m != PTR_NULL) && env.fix::<bool>(m + 0)) { 2 } else { 1 };
    }
    4 => {
    m = (env.gptr(1) as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
