pub fn g0056fab0_fn_0(env: &mut Env, value: i32) -> i32 {
    let mut __pc: u32 = 3;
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
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((value as i32) < (6 as i32)) || ((value as i32) == (8 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
