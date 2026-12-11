pub fn g00d49c20_fn_0(env: &mut Env, self_: u32, sel: i32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((4 as i32) * ((self_ as i32) as i32));
    __pc = 0;
    }
    2 => {
    return ((((2 as i32) * ((self_ as i32) as i32)) as i32) + (1 as i32));
    __pc = 1;
    }
    3 => {
    return (((self_ as i32) as i32) + (2 as i32));
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((sel as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 3 } else if __sw == ((2 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
