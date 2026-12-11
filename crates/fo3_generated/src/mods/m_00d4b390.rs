pub fn g00d4b390_fn_0(env: &mut Env, base: i32, code: i32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((base as i32) * (3 as i32));
    __pc = 0;
    }
    2 => {
    return ((((base as i32) * (2 as i32)) as i32) + (1 as i32));
    __pc = 1;
    }
    3 => {
    return ((base as i32) + (2 as i32));
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((code as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 3 } else if __sw == ((2 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
