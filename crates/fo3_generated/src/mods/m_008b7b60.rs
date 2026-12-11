pub fn g008b7b60_fn_0(env: &mut Env, usChannel: u16) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((usChannel as i32) == (1 as i32)) { 0 } else { 6 });
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((usChannel as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
