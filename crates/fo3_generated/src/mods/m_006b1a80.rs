pub fn g006b1a80_fn_0(env: &mut Env, a: i32, b: i32) -> i32 {
    let mut r: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = 9;
    r = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>((env.gptr(14) as u32) + 128) as i32) >= (114 as i32)) { 2 } else { 1 };
    }
    4 => {
    r = 5;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
