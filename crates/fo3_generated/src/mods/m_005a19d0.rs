pub fn g005a19d0_fn_0(env: &mut Env, a: i32) -> i8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return (1 as i8);
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((a as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 2 } else if __sw == ((1 as i64) as i64) { 2 } else if __sw == ((2 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
