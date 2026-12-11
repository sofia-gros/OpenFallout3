pub fn g00b66760_fn_0(env: &mut Env, a: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (((a as i32) != (252 as i32)) && ((a as i32) != (258 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
