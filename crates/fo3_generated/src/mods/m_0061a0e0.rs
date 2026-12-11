pub fn g0061a0e0_fn_0(env: &mut Env) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = 9;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(env.gptr(53) + 128) as i32) >= (93 as i32)) { 2 } else { 1 };
    }
    4 => {
    result = 8;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
