pub fn g00a77920_fn_0(env: &mut Env, aiValue: i32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((aiValue as i32) & (((aiValue as i32) - (1 as i32)) as i32)) as i32) == (0 as i32));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((aiValue as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
