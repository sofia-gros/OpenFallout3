pub fn g00e60cf0_fn_0(env: &mut Env, op: i32, val: i32) -> i32 {
    let mut __pc: u32 = 6;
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
    return ((val as i32) - (2 as i32));
    __pc = 1;
    }
    3 => {
    return ((val as i32) / (3 as i32));
    __pc = 2;
    }
    4 => {
    return ((val as i32) / (2 as i32));
    __pc = 3;
    }
    5 => {
    return val;
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((op as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 4 } else if __sw == ((3 as i64) as i64) { 3 } else if __sw == ((4 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
